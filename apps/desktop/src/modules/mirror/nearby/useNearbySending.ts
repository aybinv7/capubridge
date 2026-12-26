import { computed, shallowRef } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { toast } from "@/lib/toast";
import { invokeCommand } from "@/runtime/ipc";
import { useDeviceSendStore } from "@/stores/deviceSend.store";
import type { SendDestination } from "@/types/deviceSend.types";
import type { NearbyPhone } from "@/types/nearbyPhone.types";

/** The ways to send to a nearby phone besides dropping files on it. */
export function useNearbySending(phone: () => NearbyPhone) {
  const sends = useDeviceSendStore();
  const reading = shallowRef(false);
  const destination = computed<SendDestination>(() => ({
    kind: "nearby",
    fingerprint: phone().fingerprint,
  }));

  async function chooseFiles() {
    const to = destination.value;
    try {
      const chosen = await open({ multiple: true, title: `Send to ${phone().name}` });
      if (chosen) await sends.send(to, chosen);
    } catch (error) {
      toast.error("The files were not chosen", { description: String(error) });
    }
  }

  async function sendCopied() {
    if (reading.value) return;
    const { fingerprint } = phone();
    reading.value = true;
    try {
      const copied = await invokeCommand("copied_on_this_computer");
      if (copied.kind === "text") void sends.sendText(fingerprint, copied.text);
      else if (copied.kind === "files") void sends.send(destination.value, copied.paths);
      else toast.info("Nothing is copied yet", { description: "Copy text, a picture or files." });
    } catch (error) {
      toast.error("What you copied could not be read", { description: String(error) });
    } finally {
      reading.value = false;
    }
  }

  return { destination, reading, chooseFiles, sendCopied };
}
