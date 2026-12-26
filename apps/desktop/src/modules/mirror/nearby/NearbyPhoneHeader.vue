<script setup lang="ts">
import { computed } from "vue";
import { MonitorSmartphone } from "lucide-vue-next";
import { Select } from "@capubridge/cladd";
import IconAction from "@/shared/components/presentation/IconAction.vue";
import type { NearbyPhone } from "@/types/nearbyPhone.types";

/** Chooses between several nearby phones, and leads back to the connected one's screen. */
const props = defineProps<{ phones: NearbyPhone[]; shown: NearbyPhone; canLeave: boolean }>();
const emit = defineEmits<{ show: [fingerprint: string]; leave: [] }>();

const options = computed(() =>
  props.phones.map((phone) => ({ value: phone.fingerprint, label: phone.name })),
);
const model = computed({
  get: () => props.shown.fingerprint,
  set: (fingerprint: string) => emit("show", fingerprint),
});
</script>

<template>
  <header class="flex h-10 shrink-0 items-center gap-2 pr-1.5 pl-2">
    <Select
      v-if="props.phones.length > 1"
      v-model="model"
      :options="options"
      size="sm"
      variant="transparent"
      :outline="false"
      :keyboard-hints="false"
      aria-label="Phone to send to"
      class="w-auto min-w-0"
    >
      {{ props.shown.name }}
    </Select>
    <span v-else class="pl-1.5 text-sm font-medium text-foreground">Phone</span>
    <span class="flex-1" />
    <IconAction v-if="props.canLeave" label="Back to the connected device" @click="emit('leave')">
      <MonitorSmartphone :stroke-width="1.8" />
    </IconAction>
  </header>
</template>
