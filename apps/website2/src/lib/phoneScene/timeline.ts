import type { SceneMoment } from "./types";

const clamp = (value: number) => Math.min(1, Math.max(0, value));

const between = (progress: number, start: number, end: number) => {
  const t = clamp((progress - start) / (end - start));
  return t * t * (3 - 2 * t);
};

export const FLIGHT_START = 0.24;
export const FLIGHT_END = 0.76;

/** What the scene shows at a scroll position from 0 to 1. */
export function momentAt(progress: number): SceneMoment {
  return {
    sheet: between(progress, 0.05, 0.15),
    tap: clamp((progress - 0.17) / 0.07),
    flight: clamp((progress - FLIGHT_START) / (FLIGHT_END - FLIGHT_START)),
    sent: between(progress, 0.6, 0.68),
    awake: between(progress, 0.5, 0.74),
    opened: between(progress, 0.745, 0.77),
    card: between(progress, 0.79, 0.88),
  };
}
