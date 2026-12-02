<script setup lang="ts">
import { Checkbox } from "@capubridge/cladd";

const props = withDefaults(
  defineProps<{
    title: string;
    detail: string;
    checked: boolean;
    disabled?: boolean;
    locked?: boolean;
  }>(),
  { disabled: false, locked: false },
);

const emit = defineEmits<{ "update:checked": [value: boolean] }>();
</script>

<template>
  <label
    class="flex h-8 items-center gap-2.5 rounded-control px-2 text-xs transition-colors"
    :class="
      props.disabled || props.locked
        ? 'cursor-default'
        : 'cursor-pointer hover:bg-cladd-surface-hover'
    "
    :title="props.locked ? 'Always included: it is how a report can be read at all' : undefined"
  >
    <Checkbox
      as="span"
      size="xs"
      :model-value="props.checked && !props.disabled"
      :disabled="props.disabled || props.locked"
      :aria-label="props.title"
      @update:model-value="emit('update:checked', $event === true)"
    />
    <span class="shrink-0" :class="props.disabled ? 'text-[var(--fg-subtle)]' : 'text-foreground'">
      {{ props.title }}
    </span>
    <span class="min-w-0 flex-1 truncate text-right text-2xs text-muted-foreground tabular-nums">
      {{ props.detail }}
    </span>
  </label>
</template>
