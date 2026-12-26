import { describe, expect, test, vi } from "vite-plus/test";
import { createThumbnailCache, type ThumbnailRequest } from "../thumbnailCache";

function request(key: string, group = "a"): ThumbnailRequest<string> {
  return { key, group, source: key };
}

function setup(patch: { batchSize?: number; concurrency?: number; capacity?: number } = {}) {
  const pending: Array<{
    sources: string[];
    resolve: (blobs: Array<Blob | null>) => void;
    reject: (error: Error) => void;
  }> = [];
  const revoked: string[] = [];
  const onError = vi.fn();
  let urls = 0;
  const cache = createThumbnailCache<string>({
    read: (sources) => new Promise((resolve, reject) => pending.push({ sources, resolve, reject })),
    batchSize: 2,
    concurrency: 1,
    capacity: 100,
    ...patch,
    createUrl: () => `blob:${(urls += 1)}`,
    revokeUrl: (url) => revoked.push(url),
    onError,
  });
  const flush = () => new Promise((resolve) => setTimeout(resolve, 0));
  async function finish(index: number) {
    const batch = pending[index];
    batch?.resolve(batch.sources.map(() => new Blob(["x"])));
    await flush();
  }
  return { cache, pending, revoked, onError, flush, finish };
}

describe("thumbnail cache", () => {
  test("reads the newest requests first, a batch at a time", async () => {
    const { cache, pending, flush, finish } = setup();
    for (const key of ["1", "2", "3"]) cache.acquire(request(key));
    await flush();
    expect(pending.map((batch) => batch.sources)).toEqual([["3", "2"]]);
    await finish(0);
    expect(pending[1]?.sources).toEqual(["1"]);
    expect(cache.state("3")).toEqual({ status: "ready", url: "blob:1" });
  });

  test("a tile scrolled past before its turn is never read", async () => {
    const { cache, pending, flush, finish } = setup({ batchSize: 1 });
    cache.acquire(request("1"));
    await flush();
    cache.acquire(request("2"));
    cache.release("2");
    await finish(0);
    expect(pending).toHaveLength(1);
    expect(cache.state("2")).toBeUndefined();
  });

  test("never mixes folders or phones in one batch", async () => {
    const { cache, pending, flush, finish } = setup({ batchSize: 5 });
    cache.acquire(request("1", "a"));
    cache.acquire(request("2", "b"));
    cache.acquire(request("3", "a"));
    await flush();
    await finish(0);
    expect(pending.map((batch) => batch.sources)).toEqual([["3", "1"], ["2"]]);
  });

  test("revokes what nothing shows, oldest first, and keeps what is on screen", async () => {
    const { cache, revoked, flush, finish } = setup({ batchSize: 1, capacity: 1 });
    cache.acquire(request("1"));
    await flush();
    await finish(0);
    cache.acquire(request("2"));
    await flush();
    await finish(1);
    expect(revoked).toEqual([]);
    cache.release("1");
    expect(revoked).toEqual(["blob:1"]);
    expect(cache.state("2")?.status).toBe("ready");
  });

  test("a file without a picture is remembered, a failed read is tried again", async () => {
    const { cache, pending, onError, flush } = setup({ batchSize: 1 });
    cache.acquire(request("1"));
    await flush();
    pending[0]?.resolve([null]);
    await flush();
    cache.acquire(request("1"));
    await flush();
    expect(cache.state("1")).toEqual({ status: "none" });
    expect(pending).toHaveLength(1);

    cache.acquire(request("2"));
    await flush();
    pending[1]?.reject(new Error("device offline"));
    await flush();
    expect(onError).toHaveBeenCalledOnce();
    expect(cache.state("2")).toBeUndefined();
    cache.acquire(request("2"));
    await flush();
    expect(pending).toHaveLength(3);
  });

  test("disposing revokes everything and drops late replies", async () => {
    const { cache, revoked, flush, finish } = setup({ batchSize: 1 });
    cache.acquire(request("1"));
    await flush();
    await finish(0);
    cache.acquire(request("2"));
    await flush();
    cache.dispose();
    await finish(1);
    expect(revoked).toEqual(["blob:1"]);
    expect(cache.state("2")).toBeUndefined();
  });
});
