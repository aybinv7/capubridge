<script setup lang="ts">
import { useNearbyPhoneLookout } from "@/composables/useNearbyPhoneLookout";
import { useDevicesStore } from "@/stores/devices.store";
import { useNearbyPhonesStore } from "@/stores/nearbyPhones.store";
import { isSenderInPlace, isSenderOnScreen } from "./senderOnScreen";
import type { ShareCard } from "./shareCards";
import ShareCardView from "./ShareCardView.vue";
import { useShareCards } from "./useShareCards";
import { useSharingCommands } from "./useSharingCommands";

/** Shows what phones share, in the corner of the workspace. Mount once, inside the work column. */
const devicesStore = useDevicesStore();
const nearby = useNearbyPhonesStore();
const { cards, accept, decline, cancel, dismiss } = useShareCards();
useSharingCommands();
useNearbyPhoneLookout();

function phoneOf(card: ShareCard): HTMLElement | null {
  const onScreen = nearby.watched
    ? isSenderInPlace(card.sender, nearby.shown)
    : isSenderOnScreen(card.sender, devicesStore.selectedDevice);
  if (!onScreen) return null;
  return document.querySelector<HTMLElement>("[data-device-screen]");
}
</script>

<template>
  <section
    aria-label="Shared from your phone"
    aria-live="polite"
    class="pointer-events-none absolute right-3 bottom-3 z-40 flex flex-col items-end gap-2"
  >
    <TransitionGroup
      enter-active-class="transition-[opacity,translate,scale] duration-300 ease-cladd-settle motion-reduce:transition-none"
      leave-active-class="absolute transition-[opacity,scale] duration-200 ease-in motion-reduce:transition-none"
      move-class="transition-transform duration-300 ease-cladd-settle motion-reduce:transition-none"
      enter-from-class="translate-y-3 scale-[0.98] opacity-0"
      leave-to-class="scale-[0.97] opacity-0"
    >
      <ShareCardView
        v-for="card in cards"
        :key="card.id"
        :card="card"
        :phone="() => phoneOf(card)"
        @accept="(trust: boolean) => accept(card, trust)"
        @decline="decline(card)"
        @cancel="cancel(card)"
        @dismiss="dismiss(card.id)"
      />
    </TransitionGroup>
  </section>
</template>
