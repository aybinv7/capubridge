import { describe, expect, test, vi } from "vite-plus/test";
import { createScrollQueue, readWheel, wheelSteps } from "../mirrorScroll";

describe("readWheel", () => {
  test("one wheel step is one step at any display scale", () => {
    const scaled = readWheel({ deltaX: 0, deltaY: 80, wheelDeltaX: 0, wheelDeltaY: -120 });
    expect(wheelSteps(scaled.y)).toBe(1);
  });

  test("a touchpad keeps its small movements", () => {
    const { y } = readWheel({ deltaX: 0, deltaY: 6, wheelDeltaX: 0, wheelDeltaY: -6 });
    expect(wheelSteps(y)).toBeCloseTo(0.05);
  });

  test("falls back to the page's delta, whatever its unit", () => {
    expect(readWheel({ deltaX: 12, deltaY: -30 })).toEqual({ x: 12, y: -30 });
    expect(readWheel({ deltaX: 0, deltaY: 3, deltaMode: 1 }).y).toBe(120);
  });
});

describe("createScrollQueue", () => {
  function deferredSend() {
    const releases: (() => void)[] = [];
    const send = vi.fn(
      (_serial: string, _x: number, _y: number, _right: number, _up: number) =>
        new Promise<void>((resolve) => releases.push(resolve)),
    );
    return { send, release: () => releases.shift()?.() };
  }

  test("adds up what arrives while the phone is busy, losing no distance", async () => {
    const { send, release } = deferredSend();
    const queue = createScrollQueue({ send, onError: vi.fn() });
    queue.push("phone", 1, 1, 0, -1);
    queue.push("phone", 2, 2, 0.5, -1);
    queue.push("phone", 3, 3, 0, -0.5);
    expect(send).toHaveBeenCalledTimes(1);
    release();
    await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(2));
    expect(send).toHaveBeenLastCalledWith("phone", 3, 3, 0.5, -1.5);
  });

  test("never adds one phone's scroll to another's", async () => {
    const { send, release } = deferredSend();
    const queue = createScrollQueue({ send, onError: vi.fn() });
    queue.push("a", 1, 1, 0, 1);
    queue.push("a", 1, 1, 0, 1);
    queue.push("b", 1, 1, 0, 1);
    release();
    await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(2));
    expect(send).toHaveBeenLastCalledWith("b", 1, 1, 0, 1);
  });

  test("reports a failure and scrolls again afterwards", async () => {
    const onError = vi.fn();
    const send = vi.fn().mockRejectedValueOnce(new Error("gone")).mockResolvedValue(undefined);
    const queue = createScrollQueue({ send, onError });
    queue.push("phone", 1, 1, 0, 1);
    await vi.waitFor(() => expect(onError).toHaveBeenCalledTimes(1));
    queue.push("phone", 1, 1, 0, 40);
    await vi.waitFor(() => expect(send).toHaveBeenLastCalledWith("phone", 1, 1, 0, 16));
  });
});
