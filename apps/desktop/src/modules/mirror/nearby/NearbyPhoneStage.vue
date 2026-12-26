<script setup lang="ts">
import { computed, onMounted, onUnmounted } from "vue";
import { useNearbyPhonesStore } from "@/stores/nearbyPhones.store";
import { useUIStore } from "@/stores/ui.store";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import PhoneDropLayer from "../fileDrop/PhoneDropLayer.vue";
import MirrorDeviceFrame from "../MirrorDeviceFrame.vue";
import NearbyPhoneFace from "./NearbyPhoneFace.vue";
import NearbyPhoneHeader from "./NearbyPhoneHeader.vue";
import NearbyPhoneStep from "./NearbyPhoneStep.vue";
import { useNearbySending } from "./useNearbySending";

/** Any tall phone: its real size is unknown without debugging. */
const SCREEN = { width: 1080, height: 2340 };

/** A phone without debugging, where its mirrored screen would be. Files are dropped on it. */
const props = defineProps<{ phone: NearbyPhone; debuggingOff: boolean }>();

const nearby = useNearbyPhonesStore();
const ui = useUIStore();
const { destination, reading, chooseFiles, sendCopied } = useNearbySending(() => props.phone);
const readiness = computed(() => {
  if (props.phone.needsAllow) return "needsAllow";
  return props.phone.reachable === false ? "asleep" : "ready";
});
const canLeave = computed(() => nearby.pinned && !props.debuggingOff);
const hasHeader = computed(() => nearby.phones.length > 1 || canLeave.value);

onMounted(() => (nearby.watched = true));
onUnmounted(() => (nearby.watched = false));
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <NearbyPhoneHeader
      v-if="hasHeader"
      :phones="nearby.phones"
      :shown="props.phone"
      :can-leave="canLeave"
      @show="nearby.show($event, nearby.pinned)"
      @leave="nearby.unpin()"
    />
    <MirrorDeviceFrame
      :device-width="SCREEN.width"
      :device-height="SCREEN.height"
      class="mb-2"
      :class="hasHeader ? '' : 'mt-2'"
    >
      <NearbyPhoneStep
        v-if="props.phone.needsAllow"
        :phone="props.phone"
        :debugging-off="props.debuggingOff"
        @turn-on-debugging="ui.openDeviceManager('connect')"
      />
      <NearbyPhoneFace
        v-else
        :phone="props.phone"
        :debugging-off="props.debuggingOff"
        :reading="reading"
        @choose-files="chooseFiles"
        @send-copied="sendCopied"
        @turn-on-debugging="ui.openDeviceManager('connect')"
      />
      <template #bezel="{ radius }">
        <PhoneDropLayer :destination="destination" :radius="radius" :readiness="readiness" />
      </template>
    </MirrorDeviceFrame>
  </div>
</template>
