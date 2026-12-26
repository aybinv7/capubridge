import { computed } from "vue";
import { handsetOf } from "@/lib/sameHandset";
import { useDeviceHardwareStore } from "@/stores/deviceHardware.store";
import { useDevicesStore } from "@/stores/devices.store";
import { useNearbyPhonesStore } from "@/stores/nearbyPhones.store";

/**
 * The phone without debugging that takes the place of the mirrored screen: when there is no
 * screen to show, or when the person asked for that phone.
 */
export function useNearbyStandIn(input: { hasScreen: () => boolean; isLocal: () => boolean }) {
  const nearby = useNearbyPhonesStore();
  const devices = useDevicesStore();
  const hardware = useDeviceHardwareStore();

  /** A phone that was asked for while debugging was off makes way for its own screen. */
  const isConnected = computed(() => {
    if (!nearby.shown) return false;
    const handsets = devices.onlineDevices.map((device) => ({
      model: device.model,
      hardware: [hardware.hardwareOf(device) ?? device.serial],
    }));
    return handsetOf(nearby.shown, handsets, nearby.phones) !== null;
  });

  const phone = computed(() => {
    if (input.isLocal()) return null;
    const asked = nearby.pinned && !isConnected.value;
    return asked || !input.hasScreen() ? nearby.shown : null;
  });
  /** With a debuggable phone around, this may be that very phone. */
  const debuggingOff = computed(() => devices.onlineDevices.length === 0);

  return { phone, debuggingOff };
}
