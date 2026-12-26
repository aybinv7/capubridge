<script setup lang="ts">
import { computed, useTemplateRef } from "vue";
import type { SharedThing } from "@/data/phoneShare";
import LandingPlace from "./LandingPlace.vue";

export type ComputerPhase = "waiting" | "receiving" | "arrived" | "sending" | "sent";

const props = defineProps<{
  thing: SharedThing;
  phase: ComputerPhase;
  /** The thing arrived here once. Sending it back leaves the copy where it is. */
  kept: boolean;
}>();

const slot = useTemplateRef<HTMLElement>("slot");

const title = computed(() => {
  switch (props.phase) {
    case "waiting":
      return "Receive from phones";
    case "receiving":
      return props.thing.receiving;
    case "arrived":
      return props.thing.onComputer.title;
    case "sending":
      return "Sending";
    case "sent":
      return "Sent to the phone";
  }
});

const detail = computed(() =>
  props.phase === "waiting"
    ? "On. Phones on this Wi-Fi can find this computer."
    : props.thing.onComputer.detail,
);

const places = computed(() =>
  props.kept ? props.thing.onComputer : { folder: null, clipboard: null },
);

defineExpose({ slot });
</script>

<template>
  <div class="@container w-full max-w-[27rem]">
    <div
      class="flex items-center gap-4 rounded-2xl border border-[var(--rule-strong)] bg-[var(--surface-2)] p-3.5 shadow-[0_24px_60px_-24px_rgba(0,0,0,0.9)]"
    >
      <span
        ref="slot"
        class="grid h-20 w-20 shrink-0 place-items-center rounded-[14px] bg-[var(--background)] text-[var(--ink-2)]"
      >
        <svg
          v-if="phase === 'sent'"
          viewBox="0 0 24 24"
          class="card-in h-5 w-5"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="m5 12.5 4.5 4.5L19 7.5" />
        </svg>
      </span>
      <span :key="phase + thing.kind" class="card-in flex min-w-0 flex-col gap-1">
        <span class="text-[17px] font-medium leading-tight text-[var(--ink-0)]">{{ title }}</span>
        <span class="text-[14px] leading-snug text-[var(--ink-2)] [overflow-wrap:anywhere]">{{
          detail
        }}</span>
      </span>
    </div>
    <div class="mt-5 grid gap-3 px-3 @sm:grid-cols-2 @sm:gap-4">
      <LandingPlace icon="folder" name="Downloads/Capubridge" :holds="places.folder" />
      <LandingPlace icon="clipboard" name="Clipboard" :holds="places.clipboard" />
    </div>
  </div>
</template>

<style scoped>
.card-in {
  animation: card-in 320ms ease both;
}

@keyframes card-in {
  from {
    opacity: 0;
  }
}
</style>
