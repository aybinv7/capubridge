<script setup lang="ts">
import { onMounted, useTemplateRef, type Component } from "vue";
import type { DropPoint } from "@/runtime/ipc";

const SINK_MS = 380;

/** The dropped files going into the phone, from where they were let go. */
const props = defineProps<{ icon: Component; count: number; from: DropPoint; to: DropPoint }>();
const emit = defineEmits<{ landed: [] }>();

const tile = useTemplateRef<HTMLElement>("tile");

function at(point: DropPoint, rest: string): string {
  return `translate(${point.x}px, ${point.y}px) translate(-50%, -50%) ${rest}`;
}

onMounted(() => {
  const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!tile.value || still) {
    emit("landed");
    return;
  }
  const flight = tile.value.animate(
    [
      { transform: at(props.from, "rotate(-3deg) scale(1)"), opacity: 1 },
      { transform: at(props.to, "rotate(0deg) scale(0.2)"), opacity: 0 },
    ],
    { duration: SINK_MS, easing: "cubic-bezier(0.5, 0, 0.2, 1)", fill: "both" },
  );
  flight.onfinish = () => emit("landed");
});
</script>

<template>
  <div
    ref="tile"
    class="absolute top-0 left-0 grid size-16 place-items-center rounded-surface bg-popover text-foreground shadow-float ring-1 ring-border-subtle will-change-transform"
    aria-hidden="true"
  >
    <component :is="props.icon" :size="24" :stroke-width="1.5" />
    <span
      v-if="props.count > 1"
      class="absolute -top-1.5 -right-1.5 grid h-5 min-w-5 place-items-center rounded-full bg-brand px-1 text-2xs text-brand-foreground tabular-nums"
    >
      {{ props.count }}
    </span>
  </div>
</template>
