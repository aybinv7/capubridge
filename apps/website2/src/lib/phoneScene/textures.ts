import { Texture, type OGLRenderingContext } from "ogl";
import type { SceneShape } from "./types";

const FOLDER = "/phone-scene";
export const LIGHT_COUNT = 8;
const RETRY_AFTER = [400, 1500];

export interface SceneTextures {
  desk: Texture;
  lights: Texture[];
  picture: Texture;
  viewer: Texture;
  choose: Texture;
  sent: Texture;
  idle: Texture;
  arrived: Texture;
}

async function decodeImage(url: string): Promise<HTMLImageElement> {
  const image = new Image();
  image.decoding = "async";
  image.src = url;
  await image.decode();
  return image;
}

const pause = (duration: number) => new Promise((resolve) => setTimeout(resolve, duration));

/** Tries again after a moment, because one refused connection would cost the whole scene. */
async function loadImage(name: string): Promise<HTMLImageElement> {
  const url = `${FOLDER}/${name}.webp`;
  for (const [attempt, wait] of RETRY_AFTER.entries()) {
    try {
      return await decodeImage(attempt === 0 ? url : `${url}?again=${attempt}`);
    } catch {
      await pause(wait);
    }
  }
  return decodeImage(`${url}?again=${RETRY_AFTER.length}`);
}

function toTexture(gl: OGLRenderingContext, image: HTMLImageElement, sharpWhenSmall: boolean) {
  return new Texture(gl, {
    image,
    generateMipmaps: sharpWhenSmall,
    minFilter: sharpWhenSmall ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR,
    magFilter: gl.LINEAR,
    anisotropy: sharpWhenSmall ? 8 : 0,
    premultiplyAlpha: true,
  });
}

/** Loads everything one shape of the scene needs. Rejects when any image is missing. */
export async function loadSceneTextures(
  gl: OGLRenderingContext,
  shape: SceneShape,
): Promise<SceneTextures> {
  const load = async (name: string, sharpWhenSmall = false) =>
    toTexture(gl, await loadImage(name), sharpWhenSmall);

  const [desk, picture, viewer, choose, sent, idle, arrived, ...lights] = await Promise.all([
    load(`${shape}-desk`),
    load("evening", true),
    load("viewer", true),
    load("choose", true),
    load("sent", true),
    load("idle", true),
    load("arrived", true),
    ...Array.from({ length: LIGHT_COUNT }, (_, index) => load(`${shape}-light-${index}`)),
  ]);

  return { desk, picture, viewer, choose, sent, idle, arrived, lights };
}
