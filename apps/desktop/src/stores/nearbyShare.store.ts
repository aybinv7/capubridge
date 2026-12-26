import { defineStore } from "pinia";
import { computed, shallowRef } from "vue";
import { toast } from "@/lib/toast";
import { invokeCommand } from "@/runtime/ipc";
import type { NearbyShareStatus } from "@/types/nearbyShare.types";

/** Receiving from phones on the same network: on or off, where to, and from whom without asking. */
export const useNearbyShareStore = defineStore("nearbyShare", () => {
  const status = shallowRef<NearbyShareStatus | null>(null);
  const switching = shallowRef(false);

  const enabled = computed(() => status.value?.enabled ?? false);
  const trusted = computed(() => status.value?.trusted ?? []);

  async function refresh() {
    try {
      status.value = await invokeCommand("nearby_share_status");
    } catch (error) {
      console.error("[nearby-share] could not read the status", error);
    }
  }

  async function setEnabled(next: boolean) {
    if (switching.value) return;
    switching.value = true;
    try {
      status.value = await invokeCommand("nearby_share_set_enabled", { enabled: next });
      if (next && !status.value.listening) {
        toast.error("This computer cannot receive yet", {
          description: status.value.problem ?? undefined,
        });
      }
    } catch (error) {
      toast.error("Sharing was not changed", { description: String(error) });
      await refresh();
    } finally {
      switching.value = false;
    }
  }

  async function forget(fingerprint: string) {
    try {
      status.value = await invokeCommand("nearby_share_forget", { fingerprint });
    } catch (error) {
      toast.error("The phone was not forgotten", { description: String(error) });
    }
  }

  async function openFolder() {
    try {
      await invokeCommand("nearby_share_open_folder");
    } catch (error) {
      toast.error("The folder did not open", { description: String(error) });
    }
  }

  return { status, enabled, trusted, switching, refresh, setEnabled, forget, openFolder };
});
