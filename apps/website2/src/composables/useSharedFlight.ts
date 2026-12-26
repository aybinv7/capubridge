import { onBeforeUnmount, onMounted, shallowRef, type Ref } from "vue";

export interface Box {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Point {
  x: number;
  y: number;
}

const DURATION_MS = 860;
const SAMPLES = 28;
/** Length of the lit part of the thread, as a share of the whole thread. */
const TAIL = 0.26;

const ease = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const centre = (box: Box): Point => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

/** Lifts the thread above both ends when they sit side by side, and beside them when stacked. */
function bend(a: Point, b: Point): Point {
  const middle = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  return Math.abs(a.x - b.x) > Math.abs(a.y - b.y)
    ? { x: middle.x, y: Math.max(24, Math.min(a.y, b.y) - 90) }
    : { x: middle.x + 72, y: middle.y };
}

function along(a: Point, c: Point, b: Point, t: number): Point {
  const u = 1 - t;
  return {
    x: u * u * a.x + 2 * u * t * c.x + t * t * b.x,
    y: u * u * a.y + 2 * u * t * c.y + t * t * b.y,
  };
}

const transformOf = (box: Box) => `translate3d(${box.x}px, ${box.y}px, 0)`;

/**
 * Moves one element between two slots of a stage, along a thread. At rest the element covers its
 * slot, whatever size the stage takes.
 */
export function useSharedFlight(
  stage: Ref<HTMLElement | null>,
  traveller: Ref<HTMLElement | null>,
  light: Ref<SVGPathElement | null>,
  slotNow: () => HTMLElement | null,
) {
  const thread = shallowRef("");
  let running: Animation[] = [];
  let observer: ResizeObserver | undefined;

  function boxOf(slot: HTMLElement | null): Box | null {
    if (!slot || !stage.value) return null;
    const origin = stage.value.getBoundingClientRect();
    const rect = slot.getBoundingClientRect();
    return {
      x: rect.left - origin.left,
      y: rect.top - origin.top,
      width: rect.width,
      height: rect.height,
    };
  }

  function place(box: Box) {
    const element = traveller.value;
    if (!element) return;
    element.style.width = `${box.width}px`;
    element.style.height = `${box.height}px`;
    element.style.transform = transformOf(box);
  }

  function stop() {
    for (const animation of running) animation.cancel();
    running = [];
  }

  function rest() {
    const box = running.length ? null : boxOf(slotNow());
    if (box) place(box);
  }

  async function fly(from: Box, to: Box) {
    stop();
    place(to);
    const element = traveller.value;
    if (!element?.animate || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const [a, b] = [centre(from), centre(to)];
    const c = bend(a, b);
    thread.value = `M${a.x} ${a.y}Q${c.x} ${c.y} ${b.x} ${b.y}`;

    const steps = Array.from({ length: SAMPLES + 1 }, (_, index) => ease(index / SAMPLES));
    const frames = steps.map((t) => {
      const width = mix(from.width, to.width, t);
      const height = mix(from.height, to.height, t);
      const point = along(a, c, b, t);
      return {
        width: `${width}px`,
        height: `${height}px`,
        transform: transformOf({ x: point.x - width / 2, y: point.y - height / 2, width, height }),
      };
    });
    const glow = steps.map((t) => ({
      strokeDashoffset: `${TAIL - t}`,
      opacity: Math.min(1, (1 - t) * 6, t * 12),
    }));

    const flight = element.animate(frames, { duration: DURATION_MS });
    const trail = light.value?.animate(glow, { duration: DURATION_MS });
    running = trail ? [flight, trail] : [flight];
    try {
      await flight.finished;
    } catch {
      return;
    }
    running = [];
    rest();
  }

  onMounted(() => {
    rest();
    if (typeof ResizeObserver === "undefined" || !stage.value) return;
    observer = new ResizeObserver(rest);
    observer.observe(stage.value);
  });

  onBeforeUnmount(() => {
    observer?.disconnect();
    stop();
  });

  return { thread, tail: TAIL, boxOf, rest, fly };
}
