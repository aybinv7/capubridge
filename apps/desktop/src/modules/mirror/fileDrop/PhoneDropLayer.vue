<script setup lang="ts">
import { computed, shallowRef, useTemplateRef, type Component } from "vue";
import type { DropPoint } from "@/runtime/ipc";
import { share } from "@/shared/format/numbers";
import { sameDestination } from "@/stores/deviceSend.jobs";
import { useDeviceSendStore } from "@/stores/deviceSend.store";
import type { SendDestination } from "@/types/deviceSend.types";
import { describeHeld, describeSend, invitation, type DropReadiness } from "./dropCopy";
import DropGhost from "./DropGhost.vue";
import { dropIcon } from "./dropIcon";
import DropPill from "./DropPill.vue";
import DropRing from "./DropRing.vue";
import { useFileDrag } from "./useFileDrag";

/** Lies over a phone on screen: files let go on it are copied to the phone's Downloads. */
const props = withDefaults(
  defineProps<{
    destination: SendDestination | null;
    radius: number;
    readiness?: Exclude<DropReadiness, "missing">;
  }>(),
  { readiness: "ready" },
);

const sends = useDeviceSendStore();
const layer = useTemplateRef<HTMLElement>("layer");
const ghost = shallowRef<{
  key: number;
  icon: Component;
  count: number;
  from: DropPoint;
  to: DropPoint;
} | null>(null);
let ghosts = 0;

const { place } = useFileDrag(layer, (paths, point) => {
  if (!props.destination) return;
  release(paths, point);
  if (props.readiness === "needsAllow") sends.hold(props.destination, paths);
  else void sends.send(props.destination, paths);
});

const invited = computed<DropReadiness>(() => (props.destination ? props.readiness : "missing"));
/** Another phone's send is not shown here. */
const current = computed(() =>
  sends.current && sameDestination(sends.current.job.destination, props.destination)
    ? sends.current
    : null,
);
const held = computed(() =>
  sends.held.filter((job) => sameDestination(job.destination, props.destination)),
);
const sending = computed(() => (current.value?.phase === "sending" ? current.value : null));
const percent = computed(() =>
  sending.value?.job.kind === "files"
    ? share(sending.value.sentBytes, sending.value.totalBytes)
    : null,
);
const allSent = computed(
  () => current.value?.phase === "finished" && !current.value.report?.stopped,
);
const progress = computed(() =>
  sending.value ? (percent.value ?? 0) / 100 : allSent.value ? 1 : 0,
);
const line = computed(() => {
  if (place.value === "target") return invitation(invited.value);
  return current.value ? describeSend(current.value, sends.waiting) : describeHeld(held.value);
});
const stoppable = computed(() => {
  if (place.value === "target") return false;
  if (sending.value) return sending.value.job.kind === "files" && !sending.value.stopping;
  return !current.value && held.value.length > 0;
});

function stop() {
  if (sending.value) void sends.stop();
  else if (props.destination) sends.discardHeld(props.destination);
}

function release(paths: string[], point: DropPoint) {
  const box = layer.value?.getBoundingClientRect();
  if (!box) return;
  ghosts += 1;
  ghost.value = {
    key: ghosts,
    icon: dropIcon(paths),
    count: paths.length,
    from: { x: point.x - box.left, y: point.y - box.top },
    to: { x: box.width / 2, y: box.height / 2 },
  };
}
</script>

<template>
  <div
    ref="layer"
    class="pointer-events-none absolute inset-0 z-20"
    :data-drop="props.destination ? place : 'none'"
  >
    <DropRing
      :place="props.destination ? place : 'none'"
      :radius="props.radius"
      :send-id="current?.job.id ?? null"
      :progress="progress"
      :busy="sending !== null"
      :waiting="!current && held.length > 0"
    />
    <DropGhost
      v-if="ghost"
      :key="ghost.key"
      :icon="ghost.icon"
      :count="ghost.count"
      :from="ghost.from"
      :to="ghost.to"
      @landed="ghost = null"
    />
    <div class="absolute inset-x-3 top-4 flex justify-center">
      <Transition
        enter-active-class="transition duration-200 ease-out motion-reduce:transition-none"
        leave-active-class="transition duration-150 ease-in motion-reduce:transition-none"
        enter-from-class="-translate-y-2 opacity-0"
        leave-to-class="-translate-y-2 opacity-0"
      >
        <DropPill
          v-if="line"
          :line="line"
          :percent="place === 'target' || percent === null ? null : Math.round(percent)"
          :done="place !== 'target' && allSent"
          :stoppable="stoppable"
          @stop="stop"
        />
      </Transition>
    </div>
  </div>
</template>
