import { expect, test } from "vite-plus/test";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import { handsetOf } from "../sameHandset";

function phone(model: string | null, hardware?: string): NearbyPhone {
  return {
    fingerprint: hardware ?? "A",
    name: "Phone",
    model,
    lastSeen: 1,
    reachable: true,
    hardware,
  };
}

const redmi = { hardware: ["r4ge"], model: "24117RN76G" };
const pixel = { hardware: ["emulator-5554"], model: "Pixel_10_Pro" };

test("a phone that was met over ADB is known by its serial, whatever its model says", () => {
  const met = phone("Pixel 10 Pro", "r4ge");
  expect(handsetOf(met, [pixel, redmi], [met])).toBe(redmi);
  const away = phone("24117RN76G", "other");
  expect(handsetOf(away, [redmi], [away])).toBeNull();
});

test("any other phone is matched by model while there is no doubt", () => {
  const nearby = phone("Pixel 10 Pro");
  expect(handsetOf(nearby, [pixel, redmi], [nearby])).toBe(pixel);
  expect(handsetOf(nearby, [pixel, { ...pixel, hardware: [] }], [nearby])).toBeNull();
  expect(handsetOf(nearby, [pixel], [nearby, phone("Pixel 10 Pro", "x")])).toBeNull();
  expect(handsetOf(phone(null), [{ hardware: [], model: "" }], [])).toBeNull();
});
