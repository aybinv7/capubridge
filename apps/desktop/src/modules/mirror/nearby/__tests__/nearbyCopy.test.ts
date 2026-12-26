import { expect, test } from "vite-plus/test";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import { describePhone, timeSince } from "../nearbyCopy";

const NOW = 1_800_000_000_000;
const MINUTE = 60_000;

function phone(reachable: boolean | null): NearbyPhone {
  const lastSeen = NOW - 20 * MINUTE;
  return { fingerprint: "AB", name: "Redmi", model: null, lastSeen, reachable };
}

test("says how long ago in the largest unit that fits", () => {
  expect(timeSince(NOW + MINUTE, NOW)).toBe("a moment ago");
  expect(timeSince(NOW - 20 * MINUTE, NOW)).toBe("20 minutes ago");
  expect(timeSince(NOW - 3 * 60 * MINUTE, NOW)).toBe("3 hours ago");
  expect(timeSince(NOW - 26 * 60 * MINUTE, NOW)).toBe("yesterday");
});

test("claims that debugging is off only when no phone has it on", () => {
  expect(describePhone(phone(true), true, NOW).label).toBe("Same Wi-Fi, debugging off");
  expect(describePhone(phone(true), false, NOW).label).toBe("Same Wi-Fi");
});

test("a phone that does not answer keeps the time it was last seen", () => {
  expect(describePhone(phone(false), true, NOW)).toEqual({
    label: "Asleep or away",
    detail: "Last seen 20 minutes ago",
    tone: "asleep",
  });
  expect(describePhone(phone(null), true, NOW).tone).toBe("looking");
});
