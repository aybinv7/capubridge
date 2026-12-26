import { shallowReactive } from "vue";

export interface ThumbnailRequest<Source> {
  /** Names one version of one file: it must change when the file does. */
  key: string;
  /** Requests are only read together within one group, such as a phone's folder. */
  group: string;
  source: Source;
}

export type ThumbnailState =
  | { status: "waiting" }
  | { status: "ready"; url: string }
  | { status: "none" };

export interface ThumbnailCacheOptions<Source> {
  /** Reads one batch, in order; null where the file has no picture. */
  read: (sources: Source[], group: string) => Promise<Array<Blob | null>>;
  batchSize: number;
  concurrency: number;
  /** How many finished thumbnails stay in memory once nothing shows them. */
  capacity: number;
  createUrl?: (blob: Blob) => string;
  revokeUrl?: (url: string) => void;
  onError?: (error: unknown) => void;
}

const WAITING: ThumbnailState = { status: "waiting" };
const NONE: ThumbnailState = { status: "none" };

/**
 * Thumbnails on demand. Tiles acquire a key while they are on screen; the newest request is read
 * first, so after a fast scroll the visible tiles win and the ones scrolled past are never read.
 * Object URLs are revoked least recently used first, and never while a tile still shows them.
 */
export function createThumbnailCache<Source>(options: ThumbnailCacheOptions<Source>) {
  const createUrl = options.createUrl ?? ((blob: Blob) => URL.createObjectURL(blob));
  const revokeUrl = options.revokeUrl ?? ((url: string) => URL.revokeObjectURL(url));
  const states = shallowReactive(new Map<string, ThumbnailState>());
  const users = new Map<string, number>();
  const queue = new Map<string, ThumbnailRequest<Source>>();
  let running = 0;
  let scheduled = false;
  let disposed = false;

  function forget(key: string) {
    const state = states.get(key);
    if (state?.status === "ready") revokeUrl(state.url);
    states.delete(key);
  }

  function trim() {
    let excess = states.size - options.capacity;
    if (excess <= 0) return;
    for (const [key, state] of states) {
      if (excess <= 0) return;
      if (users.has(key) || state.status === "waiting") continue;
      forget(key);
      excess -= 1;
    }
  }

  function takeBatch(): Array<ThumbnailRequest<Source>> {
    const newestFirst = [...queue.values()].reverse();
    const group = newestFirst[0]?.group;
    const batch = newestFirst
      .filter((request) => request.group === group)
      .slice(0, options.batchSize);
    for (const request of batch) queue.delete(request.key);
    return batch;
  }

  function settle(key: string, blob: Blob | null) {
    states.set(key, blob ? { status: "ready", url: createUrl(blob) } : NONE);
  }

  async function readBatch(batch: Array<ThumbnailRequest<Source>>) {
    running += 1;
    try {
      const blobs = await options.read(
        batch.map((request) => request.source),
        batch[0]?.group ?? "",
      );
      if (disposed) return;
      batch.forEach((request, index) => settle(request.key, blobs[index] ?? null));
      trim();
    } catch (error) {
      if (disposed) return;
      for (const request of batch) states.delete(request.key);
      options.onError?.(error);
    } finally {
      running -= 1;
      pump();
    }
  }

  function pump() {
    while (!disposed && running < options.concurrency && queue.size > 0) {
      void readBatch(takeBatch());
    }
  }

  function schedule() {
    if (scheduled) return;
    scheduled = true;
    queueMicrotask(() => {
      scheduled = false;
      pump();
    });
  }

  function acquire(request: ThumbnailRequest<Source>) {
    users.set(request.key, (users.get(request.key) ?? 0) + 1);
    const state = states.get(request.key);
    if (state && state.status !== "waiting") {
      states.delete(request.key);
      states.set(request.key, state);
      return;
    }
    if (state && !queue.has(request.key)) return;
    states.set(request.key, WAITING);
    queue.delete(request.key);
    queue.set(request.key, request);
    schedule();
  }

  function release(key: string) {
    const left = (users.get(key) ?? 0) - 1;
    if (left > 0) {
      users.set(key, left);
      return;
    }
    users.delete(key);
    if (queue.delete(key)) states.delete(key);
    trim();
  }

  function dispose() {
    disposed = true;
    queue.clear();
    users.clear();
    for (const key of states.keys()) forget(key);
  }

  return {
    acquire,
    release,
    dispose,
    state: (key: string): ThumbnailState | undefined => states.get(key),
  };
}
