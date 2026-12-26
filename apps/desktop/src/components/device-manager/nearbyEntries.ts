import type { ADBDevice } from "@/types/adb.types";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import { handsetOf, type Handset } from "@/lib/sameHandset";
import type { DeviceEntry, DeviceList } from "./deviceEntries";

interface ListedHandset extends Handset {
  entry: DeviceEntry;
}

/**
 * Leaves every phone in the list once. While it is connected with debugging, that row can do
 * everything, sending included. Once it is not, the row that takes files replaces the history.
 */
export function mergeNearbyPhones(
  list: DeviceList,
  phones: readonly NearbyPhone[],
  hardwareOf: (device: ADBDevice) => string | null,
): { list: DeviceList; phones: NearbyPhone[] } {
  const listed = (entry: DeviceEntry): ListedHandset => ({
    entry,
    model: entry.device.model,
    hardware: entry.connections.map(hardwareOf).filter((serial) => serial !== null),
  });
  const live = list.live.map(listed);
  const history = [...list.recent, ...list.earlier].map(listed);

  const apart = phones.filter((phone) => handsetOf(phone, live, phones) === null);
  const replaced = new Set(apart.map((phone) => handsetOf(phone, history, phones)?.entry));
  const stays = (entry: DeviceEntry) => !replaced.has(entry);
  return {
    list: {
      live: list.live,
      recent: list.recent.filter(stays),
      earlier: list.earlier.filter(stays),
    },
    phones: apart,
  };
}
