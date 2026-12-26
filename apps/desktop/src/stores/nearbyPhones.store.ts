import { defineStore } from "pinia";
import { computed, ref, shallowRef, watch } from "vue";
import { invokeCommand } from "@/runtime/ipc";
import { useDeviceSendStore } from "@/stores/deviceSend.store";
import { useNearbyShareStore } from "@/stores/nearbyShare.store";
import type { NearbyPhone } from "@/types/nearbyPhone.types";

/** Phones on the same Wi-Fi that take files and text without debugging, or could after one step. */
export const useNearbyPhonesStore = defineStore("nearbyPhones", () => {
  const sends = useDeviceSendStore();
  const share = useNearbyShareStore();
  const allowing = shallowRef<NearbyPhone[]>([]);
  const shownFingerprint = ref<string | null>(null);
  /** The person asked for this phone, although another one shows its screen. */
  const pinned = ref(false);
  /** Whether a phone is on screen, so that its state has to stay current. */
  const watched = ref(false);
  let looking: Promise<void> | null = null;

  const phones = computed<NearbyPhone[]>(() => {
    if (!share.enabled) return allowing.value;
    const allowed = new Set(allowing.value.map((phone) => phone.fingerprint));
    const others = share.trusted.filter((phone) => !allowed.has(phone.fingerprint));
    return [
      ...allowing.value,
      ...others.map(({ fingerprint, name, trustedAt }) => ({
        fingerprint,
        name,
        model: null,
        lastSeen: trustedAt,
        reachable: null,
        needsAllow: true,
      })),
    ];
  });

  const shown = computed(
    () => phones.value.find((phone) => phone.fingerprint === shownFingerprint.value) ?? null,
  );

  /** Keeps the phone that is shown for as long as it exists, so the picture never jumps. */
  function settle() {
    if (shown.value) return;
    pinned.value = false;
    const best = phones.value.find((phone) => phone.reachable) ?? phones.value[0];
    shownFingerprint.value = best?.fingerprint ?? null;
  }
  watch(phones, settle, { flush: "sync" });

  async function read(look: boolean) {
    try {
      allowing.value = await invokeCommand("nearby_phones", { look });
    } catch (error) {
      console.error("[nearby-phones] could not be read", error);
      return;
    }
    if (!look) return;
    for (const phone of allowing.value) {
      if (phone.reachable) void sends.resume(phone.fingerprint);
    }
  }

  /** Lists the known phones without disturbing them. Those that take files come first. */
  async function list() {
    await read(false);
    await share.refresh();
  }

  /** Checks which phones answer, and sends what waited for them. */
  function look(): Promise<void> {
    looking ??= read(true).finally(() => {
      looking = null;
    });
    return looking;
  }

  function show(fingerprint: string, asked = true) {
    shownFingerprint.value = fingerprint;
    pinned.value = asked;
  }

  function unpin() {
    pinned.value = false;
  }

  return { phones, shown, pinned, watched, list, look, show, unpin };
});
