import { mkdir, stat } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

/**
 * Compresses what Blender and screens.html produced into the files the website loads.
 *
 * Run with `node assets-src/phone-scene/build-images.mjs <folder with the renders>`.
 */
const folder = process.argv[2];
const output = fileURLToPath(new URL("../../public/phone-scene", import.meta.url));
const LIGHTS = 8;
const shapes = [
  { name: "wide", desk: 1920, light: 1120 },
  { name: "tall", desk: 1260, light: 720 },
];
const screens = [
  ["viewer", 640],
  ["choose", 640],
  ["sent", 640],
  ["idle", 1440],
  ["arrived", 1440],
];

async function write(source, target, width, options) {
  const file = join(output, target);
  await sharp(join(folder, source))
    .resize({ width, withoutEnlargement: true })
    .webp({ effort: 6, ...options })
    .toFile(file);
  return (await stat(file)).size;
}

await mkdir(output, { recursive: true });
for (const { name, desk, light } of shapes) {
  let size = await write(`${name}-base.png`, `${name}-desk.webp`, desk, { quality: 86 });
  for (let index = 0; index < LIGHTS; index += 1) {
    size += await write(`${name}-light${index}.png`, `${name}-light-${index}.webp`, light, {
      quality: 76,
    });
  }
  await write(`${name}-still.png`, `${name}-still.webp`, desk, { quality: 82 });
  console.log(`${name}: ${Math.round(size / 1024)} kB`);
}

let shared = await write("evening.png", "evening.webp", 900, { quality: 82 });
for (const [name, width] of screens) {
  shared += await write(`ui/${name}.png`, `${name}.webp`, width, { quality: 88 });
}
console.log(`shared: ${Math.round(shared / 1024)} kB`);
