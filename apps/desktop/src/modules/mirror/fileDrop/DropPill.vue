<script setup lang="ts">
import { Check, X } from "lucide-vue-next";
import IconAction from "@/shared/components/presentation/IconAction.vue";
import type { DropLine } from "./dropCopy";

/** What is happening to the dropped files, in one line at the top of the phone. */
const props = defineProps<{
  line: DropLine;
  percent: number | null;
  done: boolean;
  stoppable: boolean;
}>();
const emit = defineEmits<{ stop: [] }>();
</script>

<template>
  <div
    class="flex max-w-full items-center gap-1.5 rounded-full bg-popover py-1.5 pl-3 text-xs text-foreground shadow-float ring-1 ring-border-subtle"
    :class="props.stoppable ? 'pr-1.5' : 'pr-3'"
  >
    <Check v-if="props.done" :size="14" :stroke-width="2" class="shrink-0 text-brand" />
    <p class="flex min-w-0 gap-1 whitespace-nowrap" role="status">
      <span v-if="props.line.before" class="shrink-0">{{ `${props.line.before} ` }}</span>
      <span v-if="props.line.name" class="truncate" :title="props.line.name">
        {{ props.line.name }}
      </span>
      <span v-if="props.line.after" class="shrink-0">{{ ` ${props.line.after}` }}</span>
    </p>
    <span
      v-if="props.percent !== null"
      class="shrink-0 text-muted-foreground tabular-nums"
      role="progressbar"
      aria-label="Sent to the phone"
      :aria-valuenow="props.percent"
      aria-valuemin="0"
      aria-valuemax="100"
    >
      {{ props.percent }}%
    </span>
    <IconAction
      v-if="props.stoppable"
      label="Stop sending"
      size="xs"
      position="bottom"
      class="pointer-events-auto shrink-0"
      @click="emit('stop')"
    >
      <X :stroke-width="1.8" />
    </IconAction>
  </div>
</template>
