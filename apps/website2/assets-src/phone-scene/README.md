# The desk scene of the "Phone app" section

The section draws a phone, a laptop and a flying picture over photographs of a desk that
Blender renders. Everything the website loads is committed in `public/phone-scene`, so a normal
build needs none of this. To change the scene:

1. `photo.py` renders the sunset that travels (`evening.png`).
2. `scene.py` renders the dim desk (`*-base.png`), the light the picture throws on it at eight
   points of its flight (`*-light0..7.png`), and writes the camera to `info-*.json`. It does so
   twice: `wide` for landscape windows and `tall` for upright ones.
3. `screens.html?screen=viewer|choose|sent|idle|arrived` holds what the two screens show.
   Capture each one at double size into `ui/<name>.png`.
4. `node assets-src/phone-scene/build-images.mjs <folder>` compresses all of it.
5. `node assets-src/phone-scene/export-geometry.mjs <folder>` updates `src/data/phoneScene.ts`.

`wide-still.png` and `tall-still.png` are captures of the finished scene, shown when a browser
cannot draw it.

The flight curve exists twice, in `scene.py` (`path`) and in `src/lib/phoneScene/flightPath.ts`.
Change both, or the light on the desk will not follow the picture.
