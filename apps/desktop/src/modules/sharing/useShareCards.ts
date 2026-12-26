import { onMounted, onUnmounted, shallowRef } from "vue";
import { toast } from "@/lib/toast";
import { invokeCommand, listenEvent } from "@/runtime/ipc";
import { useNearbyShareStore } from "@/stores/nearbyShare.store";
import { acceptCard, applyShareEvent, type ShareCard } from "./shareCards";

/** The shares on screen, fed by the receiver for as long as the calling component lives. */
export function useShareCards() {
  const nearbyShare = useNearbyShareStore();
  const cards = shallowRef<ShareCard[]>([]);
  let stopListening: (() => void) | null = null;
  let unmounted = false;

  onMounted(async () => {
    try {
      const stop = await listenEvent("capubridge:nearby-share", (event) => {
        cards.value = applyShareEvent(cards.value, event);
      });
      if (unmounted) stop();
      else stopListening = stop;
    } catch (error) {
      console.error("[nearby-share] could not listen for shares", error);
    }
    await nearbyShare.refresh();
  });

  onUnmounted(() => {
    unmounted = true;
    stopListening?.();
  });

  function dismiss(id: string) {
    cards.value = cards.value.filter((card) => card.id !== id);
  }

  async function accept(card: ShareCard, trust: boolean) {
    try {
      const trustAs = trust ? card.sender.name : null;
      const waiting = await invokeCommand("nearby_share_answer", {
        id: card.id,
        accept: true,
        trustAs,
      });
      if (!waiting) {
        dismiss(card.id);
        toast.info(`${card.sender.name} is no longer sharing`);
        return;
      }
      cards.value = acceptCard(cards.value, card.id);
      if (trust) await nearbyShare.refresh();
    } catch (error) {
      toast.error("The share was not accepted", { description: String(error) });
    }
  }

  async function decline(card: ShareCard) {
    dismiss(card.id);
    try {
      await invokeCommand("nearby_share_answer", { id: card.id, accept: false, trustAs: null });
    } catch (error) {
      toast.error("The phone was not told", { description: String(error) });
    }
  }

  async function cancel(card: ShareCard) {
    try {
      await invokeCommand("nearby_share_cancel", { id: card.id });
    } catch (error) {
      toast.error("The share was not stopped", { description: String(error) });
    }
  }

  return { cards, accept, decline, cancel, dismiss };
}
