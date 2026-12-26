import { onMounted, onUnmounted } from "vue";
import { listenFileDrags, type FileDragEvent } from "@/runtime/ipc";
import { useActiveContextStore } from "@/stores/activeContext.store";
import { useDeviceSendStore } from "@/stores/deviceSend.store";
import { useDevicesStore } from "@/stores/devices.store";
import { useMirrorStore } from "@/stores/mirror.store";
import { useNearbyPhonesStore } from "@/stores/nearbyPhones.store";

/** Time for the phone to take a drop before its column is put away again. */
const TAKES_DROP_WITHIN_MS = 300;

/**
 * Opens the phone's column when it is needed: at the start while only a phone without debugging
 * is known, and for files dragged into the window. Mount once.
 */
export function useNearbyPhoneReveal() {
  const context = useActiveContextStore();
  const devices = useDevicesStore();
  const mirror = useMirrorStore();
  const nearby = useNearbyPhonesStore();
  const sends = useDeviceSendStore();
  let openedForDrag = false;
  let unlisten: (() => void) | null = null;
  let gone = false;

  function hasPhoneToShow(): boolean {
    if (mirror.isDetached || context.kind === "local" || context.kind === "chrome") return false;
    return context.device?.status === "online" || nearby.shown !== null;
  }

  function putAway() {
    if (openedForDrag) mirror.close();
    openedForDrag = false;
  }

  function follow(event: FileDragEvent) {
    if (event.type === "enter") {
      if (event.paths.length === 0 || mirror.isOpen || !hasPhoneToShow()) return;
      openedForDrag = true;
      mirror.open();
    } else if (event.type === "leave") {
      putAway();
    } else if (event.type === "drop") {
      setTimeout(() => {
        const taken = sends.current !== null || sends.waiting > 0 || sends.held.length > 0;
        if (taken) openedForDrag = false;
        else putAway();
      }, TAKES_DROP_WITHIN_MS);
    }
  }

  async function showAtStart() {
    await nearby.list();
    if (devices.onlineDevices.length === 0 && hasPhoneToShow()) mirror.open();
  }

  onMounted(async () => {
    try {
      const stop = await listenFileDrags(follow);
      if (gone) stop();
      else unlisten = stop;
    } catch (error) {
      console.error("[nearby-phones] the phone will not come out for dragged files", error);
    }
  });

  onUnmounted(() => {
    gone = true;
    unlisten?.();
  });

  return { showAtStart };
}
