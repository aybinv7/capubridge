<script setup lang="ts">
import { computed } from "vue";
import type { DragPlace } from "./useFileDrag";

const STROKE_PX = 3;

/** The phone's edge: it lights up as a place to drop, then fills as the files go over. */
const props = defineProps<{
  place: DragPlace;
  radius: number;
  sendId: string | null;
  /** How much is sent, from 0 to 1. */
  progress: number;
  busy: boolean;
  /** Something waits for the phone to wake up. */
  waiting: boolean;
}>();

const corner = computed(() => Math.max(0, props.radius - STROKE_PX / 2));
const box = {
  x: STROKE_PX / 2,
  y: STROKE_PX / 2,
  style: { width: `calc(100% - ${STROKE_PX}px)`, height: `calc(100% - ${STROKE_PX}px)` },
};
const trackClass = computed(() => {
  if (props.waiting && props.place !== "target") return "stroke-warning opacity-90";
  if (props.place === "target") return "opacity-80";
  return props.place === "window" || props.busy ? "opacity-30" : "opacity-0";
});
</script>

<template>
  <svg class="absolute inset-0 size-full fill-none stroke-brand" aria-hidden="true">
    <rect
      v-bind="box"
      :rx="corner"
      :stroke-width="STROKE_PX"
      pathLength="1"
      :stroke-dasharray="props.waiting && props.place !== 'target' ? '0.012 0.012' : undefined"
      class="transition-opacity duration-150"
      :class="trackClass"
    />
    <rect
      v-if="props.sendId"
      :key="props.sendId"
      v-bind="box"
      :rx="corner"
      :stroke-width="STROKE_PX"
      stroke-linecap="round"
      pathLength="1"
      stroke-dasharray="1"
      :stroke-dashoffset="1 - props.progress"
      class="ring-fill"
      :class="props.busy ? 'opacity-100' : 'opacity-0'"
    />
  </svg>
</template>

<style scoped>
.ring-fill {
  transition:
    stroke-dashoffset 240ms linear,
    opacity 500ms ease-out 450ms;
}

.ring-fill.opacity-100 {
  transition: stroke-dashoffset 240ms linear;
}

@media (prefers-reduced-motion: reduce) {
  .ring-fill,
  .ring-fill.opacity-100 {
    transition: none;
  }
}
</style>
