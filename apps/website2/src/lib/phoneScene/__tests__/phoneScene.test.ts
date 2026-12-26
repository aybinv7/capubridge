import { Mat4, Vec3 } from "ogl";
import { describe, expect, test } from "vite-plus/test";
import { phoneScene } from "@/data/phoneScene";
import { fitScene, shapeFor } from "../fit";
import { createFlightPath } from "../flightPath";
import { momentAt } from "../timeline";

/** Twice the distance from the middle to the outermost device edge, for a scene of height 1. */
const DEVICES_WIDTH = { tall: 0.46, wide: 1.39 };

describe("fitScene", () => {
  test.each([
    [375, 812],
    [414, 736],
    [768, 1024],
    [1024, 768],
    [1440, 900],
    [1920, 1080],
    [2560, 1080],
  ])("keeps both devices inside a %i by %i window", (width, height) => {
    const windowAspect = width / height;
    const shape = shapeFor(width, height);
    const { scale, offset } = fitScene(shape, phoneScene[shape].aspect, windowAspect);

    const devicesWidth = (scale[1] * DEVICES_WIDTH[shape]) / windowAspect;
    expect(devicesWidth).toBeLessThanOrEqual(1);
    expect(offset[1] - scale[1]).toBeCloseTo(-1);
  });

  test.each([
    [375, 553, 254],
    [410, 630, 268],
    [844, 390, 200],
    [1366, 650, 213],
  ])("keeps the laptop below the headline in a %i by %i window", (width, height, headroom) => {
    const windowAspect = width / height;
    const shape = shapeFor(width, height);
    const { viewProjection, laptop } = phoneScene[shape];
    const { scale, offset } = fitScene(
      shape,
      phoneScene[shape].aspect,
      windowAspect,
      headroom / height,
    );

    const camera = new Mat4(...viewProjection).multiply(new Mat4(...laptop.matrix));
    const tops = [-0.5, 0.5].map((side) => {
      const corner = new Vec3(side * laptop.size[0], laptop.size[1] / 2, 0).applyMatrix4(camera);
      return ((1 - (corner.y * scale[1] + offset[1])) / 2) * height;
    });
    expect(Math.min(...tops)).toBeGreaterThan(headroom);
  });
});

describe("createFlightPath", () => {
  test.each(["wide", "tall"] as const)("starts and lands on the screens (%s)", (shape) => {
    const { flight } = phoneScene[shape];
    const poseAt = createFlightPath(phoneScene[shape]);

    const start = poseAt(0);
    expect([...start.position]).toEqual(flight.from.at);
    expect(start.width).toBeCloseTo(flight.from.width);

    const landed = poseAt(1);
    expect([...landed.position]).toEqual(flight.to.at);
    expect(landed.width).toBeCloseTo(flight.to.width);
    expect(landed.height).toBeCloseTo(0);
  });
});

describe("momentAt", () => {
  test("shows nothing sent at the start and everything arrived at the end", () => {
    expect(Object.values(momentAt(0)).every((value) => value === 0)).toBe(true);
    expect(Object.values(momentAt(1)).every((value) => value === 1)).toBe(true);
  });

  test("opens the window on the computer only after the picture has landed", () => {
    const opening = Array.from({ length: 101 }, (_, i) => momentAt(i / 100)).find(
      (moment) => moment.opened > 0,
    );
    expect(opening?.flight).toBeGreaterThan(0.97);
  });
});
