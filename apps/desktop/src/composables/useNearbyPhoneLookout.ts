import { computed, onMounted, onUnmounted, watch } from "vue";
import { useDocumentVisibility, useIntervalFn } from "@vueuse/core";
import { readPersisted, writePersisted } from "@/lib/persisted";
import { toast } from "@/lib/toast";
import { listenEvent } from "@/runtime/ipc";
import { useDeviceSendStore } from "@/stores/deviceSend.store";
import { useMirrorStore } from "@/stores/mirror.store";
import { useNearbyPhonesStore } from "@/stores/nearbyPhones.store";
import { useNearbyShareStore } from "@/stores/nearbyShare.store";
import type { NearbyPhone } from "@/types/nearbyPhone.types";

const LOOK_EVERY_MS = 8_000;
const LS_ANNOUNCED = "capubridge:nearby-phones-announced";

function isNames(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((entry) => typeof entry === "string");
}

/**
 * Keeps the list of nearby phones current. They are only looked for while somebody sees one or
 * something waits for one, and at once when a phone says that it woke up or moved. Mount once.
 */
export function useNearbyPhoneLookout() {
  const nearby = useNearbyPhonesStore();
  const share = useNearbyShareStore();
  const mirror = useMirrorStore();
  const sends = useDeviceSendStore();
  const visibility = useDocumentVisibility();
  let unlisten: (() => void) | null = null;
  let gone = false;

  const needed = computed(
    () => sends.held.length > 0 || (nearby.watched && visibility.value === "visible"),
  );
  const { pause, resume } = useIntervalFn(() => void nearby.look(), LOOK_EVERY_MS, {
    immediate: false,
    immediateCallback: true,
  });
  watch(needed, (now) => (now ? resume() : pause()), { immediate: true });

  /** Says once per phone that it can be sent to: its owner said yes on the phone, not here. */
  function announce(phones: NearbyPhone[]) {
    const known = readPersisted<string[]>(LS_ANNOUNCED, [], isNames);
    const fresh = phones.filter((phone) => !phone.needsAllow && !known.includes(phone.fingerprint));
    if (fresh.length === 0) return;
    writePersisted(LS_ANNOUNCED, [...known, ...fresh.map((phone) => phone.fingerprint)]);
    for (const { fingerprint, name } of fresh) {
      toast.success(`You can send to ${name} now`, {
        description: "Files and text, over Wi-Fi and without debugging.",
        action: {
          label: "Show the phone",
          onClick: () => {
            nearby.show(fingerprint);
            mirror.open();
          },
        },
      });
    }
  }

  async function onChanged() {
    await Promise.all([nearby.look(), share.refresh()]);
    announce(nearby.phones);
  }

  onMounted(async () => {
    try {
      const stop = await listenEvent("capubridge:nearby-phones", () => void onChanged());
      if (gone) stop();
      else unlisten = stop;
    } catch (error) {
      console.error("[nearby-phones] changes will not show", error);
    }
    await nearby.list();
  });

  onUnmounted(() => {
    gone = true;
    pause();
    unlisten?.();
  });
}
