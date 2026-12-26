import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { Mat4, Quat, Vec3 } from "ogl";

/**
 * Turns the camera and screen positions Blender writes next to its renders into
 * the numbers the website needs to draw on top of them.
 *
 * Run with `node assets-src/phone-scene/export-geometry.mjs <folder with info-*.json>`.
 */
const folder = process.argv[2];
const target = fileURLToPath(new URL("../../src/data/phoneScene.ts", import.meta.url));

const round = (values) => [...values].map((value) => Number(value.toFixed(5)));
const columns = (rows) =>
  new Mat4(...[0, 1, 2, 3].flatMap((column) => rows.map((row) => row[column])));

const placed = (matrix, offset) => {
  const rotation = new Quat();
  matrix.getRotation(rotation);
  return { at: round(new Vec3(...offset).applyMatrix4(matrix)), turn: round(rotation) };
};

async function layout(name) {
  const info = JSON.parse(await readFile(join(folder, `info-${name}.json`), "utf8"));
  const camera = columns(info.camera);
  const projection = new Mat4().fromPerspective({
    fov: (info.fovY * Math.PI) / 180,
    aspect: info.aspect,
    near: 0.1,
    far: 100,
  });
  const phone = columns(info.phoneMatrix);
  const laptop = columns(info.laptopMatrix);

  return {
    aspect: Number(info.aspect.toFixed(5)),
    viewProjection: round(new Mat4().multiply(projection, new Mat4().inverse(camera))),
    phone: { matrix: round(phone), size: round(info.phoneSize) },
    laptop: { matrix: round(laptop), size: round(info.laptopSize) },
    flight: {
      from: { ...placed(phone, info.phonePicture.offset), width: info.phonePicture.width },
      over: { at: round(info.mid[0]), turn: round(info.overTurn), width: info.mid[1] },
      to: {
        ...placed(laptop, info.laptopPicture.offset),
        width: Number((info.laptopPicture.height * 0.75).toFixed(5)),
      },
    },
  };
}

const scene = { wide: await layout("wide"), tall: await layout("tall") };
await writeFile(
  target,
  `import type { SceneGeometry, SceneShape } from "@/lib/phoneScene/types";\n\n` +
    `/** Written by assets-src/phone-scene/export-geometry.mjs from the Blender scene. */\n` +
    `export const phoneScene: Record<SceneShape, SceneGeometry> = ${JSON.stringify(scene, null, 2)};\n`,
);
