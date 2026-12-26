import { describe, expect, test } from "vite-plus/test";
import type { DeviceFileListEntry } from "../../filePaths";
import { isPictureOrVideo } from "../../fileKinds";
import { clipLength } from "../clipLength";
import { previewRatio } from "../previewFrame";
import { splitThumbnailFrames } from "../thumbnailFrames";

function file(name: string, entryType: DeviceFileListEntry["entryType"] = "file") {
  return { name, path: `/x/${name}`, size: 1, modified: "", entryType, permissions: "" };
}

describe("thumbnail reply", () => {
  test("splits frames in order and marks empty ones", () => {
    const bytes = new Uint8Array([2, 0, 0, 0, 7, 8, 0, 0, 0, 0, 1, 0, 0, 0, 9]);
    const frames = splitThumbnailFrames(bytes.buffer, 3);
    expect(frames.map((frame) => (frame ? [...frame] : null))).toEqual([[7, 8], null, [9]]);
  });

  test("refuses a reply that ends early", () => {
    expect(() => splitThumbnailFrames(new Uint8Array([5, 0, 0, 0, 1]).buffer, 1)).toThrow();
    expect(() => splitThumbnailFrames(new ArrayBuffer(0), 1)).toThrow();
  });
});

describe("previews", () => {
  test("clip lengths read like a player's", () => {
    expect(clipLength(2374)).toBe("0:02");
    expect(clipLength(245_000)).toBe("4:05");
    expect(clipLength(3_729_000)).toBe("1:02:09");
  });

  test("tall screenshots and panoramas are held to a comfortable shape", () => {
    expect(previewRatio({ width: 3000, height: 3000 })).toBe(1);
    expect(previewRatio({ width: 1080, height: 9000 })).toBe(4 / 5);
    expect(previewRatio({ width: 9000, height: 1000 })).toBe(16 / 9);
    expect(previewRatio(null)).toBe(4 / 3);
  });

  test("HEIC photos count as pictures, folders and TypeScript files do not", () => {
    expect(isPictureOrVideo(file("IMG_1.HEIC"))).toBe(true);
    expect(isPictureOrVideo(file("clip.mp4"))).toBe(true);
    expect(isPictureOrVideo(file("main.ts"))).toBe(false);
    expect(isPictureOrVideo(file("shots.png", "dir"))).toBe(false);
  });
});
