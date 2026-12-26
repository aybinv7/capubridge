import { Quat, Vec3 } from "ogl";
import type { SceneGeometry } from "./types";

const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export interface FlightPose {
  position: Vec3;
  rotation: Quat;
  width: number;
  /** 0 on either screen, 1 when the picture is nearest to the viewer. */
  height: number;
}

/**
 * The picture's pose along its way. The Blender scene renders its light passes on
 * this same curve (`path()` in scene.py), so both have to change together.
 */
export function createFlightPath({ flight: { from, over, to } }: SceneGeometry) {
  const start = new Vec3(...from.at);
  const end = new Vec3(...to.at);
  const bend = new Vec3(...over.at.map((value, i) => value * 2 - (start[i] + end[i]) / 2));
  const turnFrom = new Quat(...from.turn);
  const turnOver = new Quat(...over.turn);
  const turnTo = new Quat(...to.turn);

  const pose: FlightPose = { position: new Vec3(), rotation: new Quat(), width: 0, height: 0 };

  return (progress: number): FlightPose => {
    const t = progress * progress * (3 - 2 * progress);
    const rest = 1 - t;
    for (let i = 0; i < 3; i += 1) {
      pose.position[i] = start[i] * rest * rest + bend[i] * 2 * rest * t + end[i] * t * t;
    }
    if (t < 0.5) pose.rotation.copy(turnFrom).slerp(turnOver, t * 2);
    else pose.rotation.copy(turnOver).slerp(turnTo, t * 2 - 1);
    pose.height = Math.sin(Math.PI * t);
    pose.width = lerp(lerp(from.width, to.width, t), over.width, pose.height);
    return pose;
  };
}
