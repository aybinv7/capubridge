import type { SceneShape } from "./types";

export interface SceneFit {
  scale: [number, number];
  offset: [number, number];
}

const UPRIGHT_BELOW = 1.2;
const LARGEST: Record<SceneShape, number> = { tall: 1.12, wide: 1 };
/** The part of each render that has to stay visible, as width to height. */
const CORE_ASPECT: Record<SceneShape, number> = { tall: 0.51, wide: 1.5 };
/** Where the laptop's upper edge is in each render, measured from below. */
const DEVICES_TOP: Record<SceneShape, number> = { tall: 0.61, wide: 0.69 };

export const shapeFor = (width: number, height: number): SceneShape =>
  width / height < UPRIGHT_BELOW ? "tall" : "wide";

/**
 * Places the rendered desk in the window. Its lower edge always meets the window's
 * lower edge, because the free space belongs above, where the headline is. `headroom`
 * is the share of the window's height that the devices must leave to it.
 */
export function fitScene(
  shape: SceneShape,
  sceneAspect: number,
  windowAspect: number,
  headroom = 0,
): SceneFit {
  const byWidth = windowAspect / CORE_ASPECT[shape];
  const byHeight = (1 - headroom) / DEVICES_TOP[shape];
  const scaleY = Math.min(byWidth, byHeight, LARGEST[shape]);
  return { scale: [(scaleY * sceneAspect) / windowAspect, scaleY], offset: [0, scaleY - 1] };
}
