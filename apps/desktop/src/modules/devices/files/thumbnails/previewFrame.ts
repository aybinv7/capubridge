const FALLBACK_RATIO = 4 / 3;
const TALLEST_RATIO = 4 / 5;
const WIDEST_RATIO = 16 / 9;

interface Dimensions {
  width: number | null;
  height: number | null;
}

/**
 * The shape of the preview well: the picture's own ratio where that stays comfortable, clamped so
 * a tall screenshot or a panorama cannot push the file's facts out of the pane.
 */
export function previewRatio(media: Dimensions | null): number {
  if (!media?.width || !media.height) return FALLBACK_RATIO;
  return Math.min(WIDEST_RATIO, Math.max(TALLEST_RATIO, media.width / media.height));
}
