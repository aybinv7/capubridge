<script setup lang="ts">
import { computed } from "vue";
import { Button, Link, StatusDot } from "@capubridge/cladd";
import { useMinuteClock } from "@/shared/composables/useMinuteClock";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import { describePhone } from "./nearbyCopy";

/** What stands on a phone whose screen cannot be shown. */
const props = defineProps<{ phone: NearbyPhone; debuggingOff: boolean; reading: boolean }>();
const emit = defineEmits<{ chooseFiles: []; sendCopied: []; turnOnDebugging: [] }>();

const DOT = { ready: "lime", asleep: "yellow", looking: "brand" } as const;

const now = useMinuteClock();
const state = computed(() => describePhone(props.phone, props.debuggingOff, now.value));
</script>

<template>
  <div
    class="flex size-full flex-col items-center gap-1.5 overflow-hidden bg-surface-1 px-5 pt-[20%] pb-5 text-center"
  >
    <h2 class="max-w-full truncate text-base font-medium text-foreground" :title="props.phone.name">
      {{ props.phone.name }}
    </h2>
    <div class="flex flex-col gap-0.5" role="status">
      <p class="flex items-center justify-center gap-1.5 text-xs text-muted-foreground">
        <StatusDot :color="DOT[state.tone]" :pulse="state.tone === 'looking'" />
        {{ state.label }}
      </p>
      <p v-if="state.detail" class="text-2xs text-[var(--fg-subtle)]">{{ state.detail }}</p>
    </div>
    <div class="mt-4 flex w-full max-w-56 flex-col gap-2">
      <Button variant="solid" surface-level="+2" size="sm" @click="emit('chooseFiles')">
        Choose files
      </Button>
      <Button
        variant="solid"
        surface-level="+2"
        size="sm"
        :loading="props.reading"
        @click="emit('sendCopied')"
      >
        Send what I copied
      </Button>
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
