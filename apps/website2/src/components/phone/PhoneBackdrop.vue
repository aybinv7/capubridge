<script setup lang="ts">
import type { SharedKind } from "@/data/phoneShare";
import SharedItem from "./SharedItem.vue";

/** The app the thing is shared from, dimmed behind the share sheet. */
defineProps<{ kind: SharedKind }>();

const LINES = [92, 100, 84, 96, 58];
</script>

<template>
  <div :key="kind" class="backdrop absolute inset-0 overflow-hidden">
    <div v-if="kind === 'picture'" class="absolute inset-x-0 top-6 h-[11.5rem] opacity-55">
      <SharedItem kind="picture" />
    </div>
    <div v-else class="flex flex-col gap-3 px-5 pt-7 opacity-60">
      <span v-if="kind === 'link'" class="mb-2 h-8 rounded-full bg-white/10" />
      <span class="h-4 w-3/5 rounded bg-white/25" />
      <span
        v-for="width in LINES"
        :key="width"
        class="h-2 rounded bg-white/12"
        :style="{ width: `${width}%` }"
      />
    </div>
  </div>
</template>

<style scoped>
.backdrop {
  animation: backdrop-in 360ms ease both;
}

@keyframes backdrop-in {
  from {
    opacity: 0;
  }
}
</style>
