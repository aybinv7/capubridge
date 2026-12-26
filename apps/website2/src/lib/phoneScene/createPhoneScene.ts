import { Geometry, Mat3, Mat4, Mesh, Plane, Program, Renderer, Vec3 } from "ogl";
import { phoneScene } from "@/data/phoneScene";
import { fitScene } from "./fit";
import { createFlightPath } from "./flightPath";
import {
  deskFragment,
  deskVertex,
  laptopFragment,
  phoneFragment,
  pictureFragment,
  pictureVertex,
  screenVertex,
} from "./shaders";
import { LIGHT_COUNT, loadSceneTextures, type SceneTextures } from "./textures";
import type { SceneGeometry, SceneMoment, SceneShape } from "./types";

const MAX_PIXEL_RATIO = 2;
const HOME_LIGHT = 0.4;
const ONE = new Vec3(1, 1, 1);
const PHONE_BODY = [0.77, 1.61];

/** Maps a point of the window onto the phone's front, so the phone can cover the laptop behind it. */
function phoneFromWindow({ viewProjection, phone }: SceneGeometry): Mat3 {
  const m = new Mat4().multiply(new Mat4(...viewProjection), new Mat4(...phone.matrix));
  return new Mat3(m[0], m[1], m[3], m[4], m[5], m[7], m[12], m[13], m[15]).inverse();
}

export interface PhoneScene {
  /** `headroom` is how many pixels at the top the devices must stay out of. */
  resize: (width: number, height: number, headroom: number) => void;
  draw: (moment: SceneMoment, shown: number) => void;
  destroy: () => void;
}

/**
 * Draws the desk with the phone, the laptop and the flying picture.
 *
 * The desk is a photograph rendered in Blender, and so is the light the picture
 * throws on it at eight points of its way. Drawing a frame only blends the two
 * nearest of them and places three flat meshes, which is why it stays smooth on
 * a phone. Throws when WebGL 2 is missing or an image does not load.
 */
export async function createPhoneScene(
  canvas: HTMLCanvasElement,
  shape: SceneShape,
): Promise<PhoneScene> {
  const geometry = phoneScene[shape];
  const renderer = new Renderer({
    canvas,
    alpha: true,
    antialias: true,
    premultipliedAlpha: true,
    depth: false,
    dpr: Math.min(window.devicePixelRatio, MAX_PIXEL_RATIO),
  });
  const { gl } = renderer;
  if (!renderer.isWebgl2) throw new Error("The phone scene needs WebGL 2");

  const release = () => gl.getExtension("WEBGL_lose_context")?.loseContext();
  let textures: SceneTextures;
  try {
    textures = await loadSceneTextures(gl, shape);
  } catch (error) {
    release();
    throw error;
  }

  const scale = { value: [1, 1] };
  const offset = { value: [0, 0] };
  const shown = { value: 0 };
  const viewProjection = { value: new Mat4(...geometry.viewProjection) };
  const placement = { uScale: scale, uOffset: offset, uViewProjection: viewProjection };

  const quad = new Geometry(gl, {
    position: { size: 2, data: new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]) },
  });
  const makeProgram = (vertex: string, fragment: string, uniforms: Record<string, unknown>) => {
    const program = new Program(gl, {
      vertex,
      fragment,
      uniforms,
      transparent: true,
      depthTest: false,
      depthWrite: false,
      cullFace: false,
    });
    return program;
  };
  const makeQuad = (program: Program) => {
    const mesh = new Mesh(gl, { geometry: quad, program, mode: gl.TRIANGLE_STRIP });
    mesh.frustumCulled = false;
    return mesh;
  };

  const desk = makeProgram(deskVertex, deskFragment, {
    uScale: scale,
    uOffset: offset,
    uShown: shown,
    tDesk: { value: textures.desk },
    tLightHome: { value: textures.lights[0] },
    tLightA: { value: textures.lights[0] },
    tLightB: { value: textures.lights[1] },
    uBlend: { value: 0 },
    uHome: { value: 0 },
    uSideFade: { value: 0.03 },
  });
  desk.setBlendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  const phone = makeProgram(screenVertex, phoneFragment, {
    ...placement,
    uShown: shown,
    uModel: { value: new Mat4(...geometry.phone.matrix) },
    uSize: { value: geometry.phone.size },
    tViewer: { value: textures.viewer },
    tChoose: { value: textures.choose },
    tSent: { value: textures.sent },
    uSheet: { value: 0 },
    uTap: { value: 0 },
    uSent: { value: 0 },
  });
  phone.setBlendFunc(gl.ONE, gl.ONE);

  const laptop = makeProgram(screenVertex, laptopFragment, {
    ...placement,
    uShown: shown,
    uModel: { value: new Mat4(...geometry.laptop.matrix) },
    uSize: { value: geometry.laptop.size },
    tIdle: { value: textures.idle },
    tArrived: { value: textures.arrived },
    uAwake: { value: 0 },
    uOpened: { value: 0 },
    uCard: { value: 0 },
    uPhoneFromWindow: { value: phoneFromWindow(geometry) },
    uPhoneBody: { value: PHONE_BODY },
  });
  laptop.setBlendFunc(gl.ONE, gl.ONE);

  const pictureModel = new Mat4();
  const picture = makeProgram(pictureVertex, pictureFragment, {
    ...placement,
    uModel: { value: pictureModel },
    uWidth: { value: 1 },
    uBend: { value: 0 },
    uSway: { value: 0 },
    uHeight: { value: 0 },
    uRadius: { value: 0 },
    uVisible: { value: 0 },
    tPicture: { value: textures.picture },
  });
  picture.setBlendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  const sheet = new Plane(gl, { width: 2, height: 2, widthSegments: 28, heightSegments: 36 });
  const pictureMesh = new Mesh(gl, { geometry: sheet, program: picture });
  pictureMesh.frustumCulled = false;
  const layers = [makeQuad(desk), makeQuad(phone), makeQuad(laptop), pictureMesh];
  const pathAt = createFlightPath(geometry);

  function resize(width: number, height: number, headroom: number) {
    renderer.setSize(width, height);
    const fit = fitScene(shape, geometry.aspect, width / height, headroom / height);
    scale.value = fit.scale;
    offset.value = fit.offset;
    desk.uniforms.uSideFade.value = fit.scale[0] < 1 ? 0.2 : 0.02;
  }

  function draw(moment: SceneMoment, opacity: number) {
    shown.value = opacity;

    const along = moment.flight * (LIGHT_COUNT - 1);
    const nearest = Math.min(LIGHT_COUNT - 2, Math.floor(along));
    desk.uniforms.tLightA.value = textures.lights[nearest];
    desk.uniforms.tLightB.value = textures.lights[nearest + 1];
    desk.uniforms.uBlend.value = along - nearest;
    desk.uniforms.uHome.value = HOME_LIGHT * Math.min(1, along);

    phone.uniforms.uSheet.value = moment.sheet;
    phone.uniforms.uTap.value = moment.tap;
    phone.uniforms.uSent.value = moment.sent;
    laptop.uniforms.uAwake.value = moment.awake;
    laptop.uniforms.uOpened.value = moment.opened;
    laptop.uniforms.uCard.value = moment.card;

    const pose = pathAt(moment.flight);
    pictureModel.compose(pose.rotation, pose.position, ONE);
    picture.uniforms.uWidth.value = pose.width;
    picture.uniforms.uHeight.value = pose.height;
    picture.uniforms.uBend.value = pose.height * 0.62 * Math.cos(Math.PI * moment.flight * 1.1);
    picture.uniforms.uSway.value = moment.flight * 9;
    picture.uniforms.uRadius.value = pose.height * 0.045;
    picture.uniforms.uVisible.value =
      Math.min(1, moment.flight * 40) * (1 - moment.opened) * opacity;

    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, gl.canvas.width, gl.canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    for (const layer of layers) layer.draw();
  }

  return { resize, draw, destroy: release };
}
