import { expect, test } from "vite-plus/test";
import type { ADBDevice } from "@/types/adb.types";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import type { DeviceEntry } from "../deviceEntries";
import { mergeNearbyPhones } from "../nearbyEntries";

function entry(serial: string, isStale = false): DeviceEntry {
  const device: ADBDevice = {
    serial,
    model: "24117RN76G",
    product: "tanzanite_global",
    transportId: "1",
    deviceKind: "physical",
    connectionType: "usb",
    status: "online",
    isStale,
  };
  return { device, connections: [device] };
}

const phone: NearbyPhone = {
  fingerprint: "A",
  name: "Redmi Note 14",
  model: "24117RN76G",
  lastSeen: 1,
  reachable: true,
  hardware: "r4ge",
};
const serialOf = (device: ADBDevice) => device.serial;

test("a phone that is connected with debugging is only listed as that device", () => {
  const list = { live: [entry("r4ge")], recent: [], earlier: [] };
  const merged = mergeNearbyPhones(list, [phone], serialOf);
  expect(merged.phones).toEqual([]);
  expect(merged.list).toEqual(list);
});

test("once debugging is off, the phone replaces its own history and nobody else's", () => {
  const other = entry("ffff", true);
  const list = { live: [], recent: [entry("r4ge", true), other], earlier: [] };
  const merged = mergeNearbyPhones(list, [phone], serialOf);
  expect(merged.phones).toEqual([phone]);
  expect(merged.list.recent).toEqual([other]);
});
