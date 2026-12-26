<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from "vue";
import { useInView } from "@/composables/useInView";
import { useWhenNear } from "@/composables/useWhenNear";
import type { PhoneScene } from "@/lib/phoneScene/createPhoneScene";
import { shapeFor } from "@/lib/phoneScene/fit";
import { momentAt } from "@/lib/phoneScene/timeline";
import type { SceneShape } from "@/lib/phoneScene/types";

const props = defineProps<{
  /** How far the section has scrolled, 0 to 1. */
  progress: number;
  /** Jump to the scroll position instead of gliding there. */
  still: boolean;
  /** Pixels at the top that belong to the headline. */
  headroom: number;
}>();
const emit = defineEmits<{ failed: [] }>();

const GLIDE = 9;
const FADE_IN_SECONDS = 0.7;
const SETTLED = 0.0004;

const host = useTemplateRef<HTMLElement>("host");
const canvas = useTemplateRef<HTMLCanvasElement>("canvas");
const { inView } = useInView(host);

const shape = ref<SceneShape>();

let scene: PhoneScene | undefined;
let building = 0;
let current = 0;
let opacity = 0;
let frame = 0;
let last = 0;
let observer: ResizeObserver | undefined;

function render(now: number) {
  frame = 0;
  if (!scene) return;
  const elapsed = last ? Math.min(0.05, (now - last) / 1000) : 0.016;
  last = now;

  const distance = props.progress - current;
  current = props.still ? props.progress : current + distance * (1 - Math.exp(-GLIDE * elapsed));
  opacity = props.still ? 1 : Math.min(1, opacity + elapsed / FADE_IN_SECONDS);
  scene.draw(momentAt(current), opacity);

  if (Math.abs(props.progress - current) > SETTLED || opacity < 1) requestDraw();
  else last = 0;
}

function requestDraw() {
  if (frame || !scene || !inView.value) return;
  frame = requestAnimationFrame(render);
}

async function build() {
  const frameElement = host.value;
  if (!frameElement) return;
  const { clientWidth, clientHeight } = frameElement;
  const wanted = shapeFor(clientWidth, clientHeight);
  if (wanted === shape.value) {
    scene?.resize(clientWidth, clientHeight, props.headroom);
    requestDraw();
    return;
  }

  const turn = (building += 1);
  scene?.destroy();
  scene = undefined;
  shape.value = wanted;
  await nextTick();
  if (!canvas.value) return;

  try {
    const { createPhoneScene } = await import("@/lib/phoneScene/createPhoneScene");
    const next = await createPhoneScene(canvas.value, wanted);
    if (turn !== building) {
      next.destroy();
      return;
    }
    scene = next;
    scene.resize(frameElement.clientWidth, frameElement.clientHeight, props.headroom);
    current = props.progress;
    requestDraw();
  } catch (error) {
    if (turn !== building) return;
    console.warn("The phone scene could not be drawn", error);
    emit("failed");
  }
}

watch(() => props.progress, requestDraw);
watch(inView, requestDraw);
watch(
  () => props.headroom,
  () => {
    if (scene) void build();
  },
);
useWhenNear(host, () => void build());

onMounted(() => {
  if (!host.value || typeof ResizeObserver === "undefined") return;
  observer = new ResizeObserver(() => {
    if (shape.value) void build();
  });
  observer.observe(host.value);
});

onBeforeUnmount(() => {
  building += 1;
  observer?.disconnect();
  if (frame) cancelAnimationFrame(frame);
  scene?.destroy();
});
</script>

<template>
  <div ref="host" aria-hidden="true">
    <canvas :key="shape" ref="canvas" class="block" />
  </div>
</template>
