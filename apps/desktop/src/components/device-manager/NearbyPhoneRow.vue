<script setup lang="ts">
import { computed } from "vue";
import { ListButton, StatusDot } from "@capubridge/cladd";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import DeviceKindIcon from "./DeviceKindIcon.vue";

/** A phone that takes files and text over Wi-Fi, without debugging. */
const props = defineProps<{ phone: NearbyPhone }>();
const emit = defineEmits<{ select: [] }>();

const state = computed(() => {
  if (props.phone.needsAllow)
    return { color: "brand", label: "One step left on the phone" } as const;
  if (props.phone.reachable === false) return { color: "yellow", label: "Asleep or away" } as const;
  return { color: "green", label: "Files and text over Wi-Fi" } as const;
});
</script>

<template>
  <ListButton
    size="md"
    data-roving-item
    tight-focus-ring
    class="w-full"
    content-class-name="gap-2.5 px-2.5 py-1.5"
    icon-class-name="text-muted-foreground"
    @click="emit('select')"
  >
    <template #icon>
      <DeviceKindIcon />
    </template>
    <span class="truncate text-sm font-medium text-foreground">{{ props.phone.name }}</span>
    <template #footer>
      <span class="flex items-center gap-1.5 text-2xs font-normal text-muted-foreground">
        <StatusDot :color="state.color" size="xs" />
        {{ state.label }}
      </span>
    </template>
  </ListButton>
</template>
