import { watch } from "vue";
import { invokeCommand } from "@/runtime/ipc";
import { useDeviceSendStore } from "@/stores/deviceSend.store";
import { useDevicesStore } from "@/stores/devices.store";
import { useNearbyShareStore } from "@/stores/nearbyShare.store";

/**
 * While a phone is connected with debugging, gets it and this computer to know each other, so
 * that files can still go there once debugging is off. Each connection is asked once, and again
 * after files showed that a helper was installed meanwhile. Emulators are always reached with
 * debugging, so there is nothing to prepare for. Mount once.
 */
export function usePhoneMeetings() {
  const devices = useDevicesStore();
  const share = useNearbyShareStore();
  const sends = useDeviceSendStore();
  const asked = new Set<string>();
  const met = new Set<string>();

  async function meet(serial: string) {
    asked.add(serial);
    try {
      if (await invokeCommand("phone_helper_meet", { serial })) met.add(serial);
    } catch (error) {
      console.warn("[phone-helper] a connected phone was not met", error);
    }
  }

  function connectedPhones(): string[] {
    if (!share.status?.listening) return [];
    return devices.onlineDevices
      .filter((device) => !device.isStale && device.deviceKind !== "emulator")
      .map((device) => device.serial);
  }

  watch(
    () => ({ online: connectedPhones() }),
    ({ online }) => {
      for (const serial of asked) {
        if (online.includes(serial)) continue;
        asked.delete(serial);
        met.delete(serial);
      }
      for (const serial of online) if (!asked.has(serial)) void meet(serial);
    },
    { immediate: true },
  );

  watch(
    () => sends.current,
    (send) => {
      if (send?.phase !== "finished" || send.job.destination.kind !== "adb") return;
      const { serial } = send.job.destination;
      if (send.report?.shownOnPhone && asked.has(serial) && !met.has(serial)) void meet(serial);
    },
  );
}
