/**
 * A small copy of a picture, so a grid of photos the phone has not indexed does not keep every
 * original in memory. SVG has no pixels to shrink and is returned as it is.
 */
export async function shrinkImage(picture: Blob, maxEdge: number): Promise<Blob> {
  if (picture.type === "image/svg+xml") return picture;
  const bitmap = await createImageBitmap(picture);
  try {
    const scale = Math.min(1, maxEdge / Math.max(bitmap.width, bitmap.height));
    const width = Math.max(1, Math.round(bitmap.width * scale));
    const height = Math.max(1, Math.round(bitmap.height * scale));
    const canvas = new OffscreenCanvas(width, height);
    const context = canvas.getContext("2d");
    if (!context) return picture;
    context.imageSmoothingQuality = "high";
    context.drawImage(bitmap, 0, 0, width, height);
    return await canvas.convertToBlob({ type: "image/webp", quality: 0.82 });
  } finally {
    bitmap.close();
  }
}
