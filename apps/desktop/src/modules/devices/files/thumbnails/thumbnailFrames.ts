const LENGTH_BYTES = 4;

/**
 * Splits the reply of `adb_media_thumbnails`: a little-endian `u32` length and its bytes per
 * requested item, in request order. An empty frame means the phone has no picture for that item.
 */
export function splitThumbnailFrames(
  buffer: ArrayBuffer,
  count: number,
): Array<Uint8Array<ArrayBuffer> | null> {
  const view = new DataView(buffer);
  const frames: Array<Uint8Array<ArrayBuffer> | null> = [];
  let offset = 0;
  for (let index = 0; index < count; index += 1) {
    if (offset + LENGTH_BYTES > buffer.byteLength) {
      throw new Error("The thumbnail reply ended early");
    }
    const length = view.getUint32(offset, true);
    offset += LENGTH_BYTES;
    if (offset + length > buffer.byteLength) throw new Error("The thumbnail reply ended early");
    frames.push(length > 0 ? new Uint8Array(buffer, offset, length) : null);
    offset += length;
  }
  return frames;
}
