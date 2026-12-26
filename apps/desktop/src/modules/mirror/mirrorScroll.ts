/** What a wheel reports for one step, in the units Windows and Chromium share. */
export const WHEEL_STEP = 120;

/** The most steps scrcpy accepts in one event. */
const MAX_STEPS = 16;

const LINE_HEIGHT_PX = 40;
const PAGE_HEIGHT_PX = 800;

/** `wheelDelta*` is not standard, but Chromium still fills it with the system's own step count. */
interface WheelReading {
  deltaX: number;
  deltaY: number;
  deltaMode?: number;
  wheelDeltaX?: number;
  wheelDeltaY?: number;
}

/** How far a wheel moved, 120 per step, positive right and down. */
export interface WheelTravel {
  x: number;
  y: number;
}

function inPixels(delta: number, mode: number | undefined): number {
  if (mode === 1) return delta * LINE_HEIGHT_PX;
  if (mode === 2) return delta * PAGE_HEIGHT_PX;
  return delta;
}

/**
 * Reads a wheel or touchpad event. The page's own delta depends on display scaling, so the
 * system's count is used when there is one.
 */
export function readWheel(event: WheelReading): WheelTravel {
  const systemX = event.wheelDeltaX ?? 0;
  const systemY = event.wheelDeltaY ?? 0;
  if (systemX !== 0 || systemY !== 0) return { x: 0 - systemX, y: 0 - systemY };
  return {
    x: inPixels(event.deltaX, event.deltaMode),
    y: inPixels(event.deltaY, event.deltaMode),
  };
}

/** Steps for scrcpy. A touchpad gives fractions of a step, which is what keeps it smooth. */
export function wheelSteps(delta: number): number {
  return delta / WHEEL_STEP;
}

interface PendingScroll {
  serial: string;
  x: number;
  y: number;
  right: number;
  up: number;
}

interface ScrollQueueOptions {
  send: (serial: string, x: number, y: number, right: number, up: number) => Promise<unknown>;
  onError: (cause: unknown) => void;
}

function clampSteps(steps: number): number {
  return Math.max(-MAX_STEPS, Math.min(MAX_STEPS, steps));
}

/**
 * Sends one scroll at a time and adds up what arrives meanwhile. A touchpad reports faster than
 * a phone over Wi-Fi answers; queueing every report would keep the page moving after the
 * fingers stopped.
 */
export function createScrollQueue(options: ScrollQueueOptions) {
  let pending: PendingScroll | null = null;
  let sending = false;

  async function drain() {
    if (sending) return;
    sending = true;
    try {
      while (pending) {
        const next: PendingScroll = pending;
        pending = null;
        await options.send(
          next.serial,
          next.x,
          next.y,
          clampSteps(next.right),
          clampSteps(next.up),
        );
      }
    } catch (cause) {
      pending = null;
      options.onError(cause);
    } finally {
      sending = false;
    }
  }

  function push(serial: string, x: number, y: number, right: number, up: number) {
    const earlier = pending?.serial === serial ? pending : null;
    pending = {
      serial,
      x,
      y,
      right: (earlier?.right ?? 0) + right,
      up: (earlier?.up ?? 0) + up,
    };
    void drain();
  }

  return { push };
}
