<script setup lang="ts">
import { Link, StatusDot } from "@capubridge/cladd";
import type { NearbyPhone } from "@/types/nearbyPhone.types";

/** What stands on a phone that shared here before but does not take files from here yet. */
const props = defineProps<{ phone: NearbyPhone; debuggingOff: boolean }>();
const emit = defineEmits<{ turnOnDebugging: [] }>();

const STEPS = ["Share any photo to Capubridge", "Tap Allow when it asks"];
</script>

<template>
  <div
    class="flex size-full flex-col items-center gap-1.5 overflow-hidden bg-surface-1 px-5 pt-[20%] pb-5 text-center"
  >
    <h2 class="max-w-full truncate text-base font-medium text-foreground" :title="props.phone.name">
      {{ props.phone.name }}
    </h2>
    <p class="flex items-center justify-center gap-1.5 text-xs text-muted-foreground" role="status">
      <StatusDot color="brand" pulse />
      Waiting for your phone
    </p>
    <div class="mt-5 flex w-full max-w-56 flex-col gap-3 text-left">
      <p class="text-xs font-medium text-foreground">On the phone, only once:</p>
      <ol class="flex flex-col gap-2">
        <li v-for="(step, index) in STEPS" :key="step" class="flex items-baseline gap-2.5 text-xs">
          <span class="font-mono text-2xs text-[var(--fg-subtle)]">{{ index + 1 }}</span>
          <span class="text-muted-foreground">{{ step }}</span>
        </li>
      </ol>
      <p class="text-2xs text-[var(--fg-subtle)]">
        You can already drop files here. They go as soon as you tap Allow.
      </p>
    </div>
    <p v-if="props.debuggingOff" class="mt-auto text-2xs text-[var(--fg-subtle)]">
      <Link
        class="text-muted-foreground underline underline-offset-3"
        @click="emit('turnOnDebugging')"
      >
        Turn on debugging
      </Link>
      to see its screen
    </p>
  </div>
</template>
