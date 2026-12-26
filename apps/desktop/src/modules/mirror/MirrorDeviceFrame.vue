<script setup lang="ts">
import { computed, ref } from "vue";
import { useElementSize } from "@vueuse/core";
import { fitDeviceFrame } from "./deviceFrame";

const props = withDefaults(
  defineProps<{ deviceWidth: number; deviceHeight: number; bare?: boolean }>(),
  { bare: false },
);

const well = ref<HTMLElement | null>(null);
const screen = ref<HTMLElement | null>(null);
const { width: areaWidth, height: areaHeight } = useElementSize(well);

const frame = computed(() =>
  fitDeviceFrame({
    areaWidth: areaWidth.value,
    areaHeight: areaHeight.value,
    deviceWidth: props.deviceWidth,
    deviceHeight: props.deviceHeight,
    bare: props.bare,
  }),
);

/**
 * The room inside the well, which a Responsive page fills at 100%. A web page sits flush in a
 * square well: the native page cannot be clipped to rounded corners, so a padded, rounded well
 * only framed it with a gap.
 */
const area = computed(() => ({ width: areaWidth.value, height: areaHeight.value }));

const bezelStyle = computed(() => ({
  width: `${frame.value.width}px`,
  height: `${frame.value.height}px`,
  padding: `${frame.value.bezel}px`,
  borderRadius: `${frame.value.outerRadius}px`,
}));

const screenStyle = computed(() => ({ borderRadius: `${frame.value.innerRadius}px` }));

defineExpose({ well, screen, frame, area });
</script>

<template>
  <div
    ref="well"
    class="relative mx-2 flex min-h-0 flex-1 items-center justify-center overflow-hidden"
    :class="props.bare ? '' : 'rounded-well bg-surface-cut p-2 shadow-cut'"
  >
    <div
      v-if="$slots.overlay"
      class="pointer-events-none absolute inset-x-0 top-3 z-10 flex justify-center px-3"
    >
      <slot name="overlay" />
    </div>
    <div
      v-show="frame.width > 0"
      class="relative shrink-0 transition-transform duration-300 ease-out has-data-[drop=target]:-translate-y-1 has-data-[drop=target]:scale-[1.012] motion-reduce:transition-none"
      :class="props.bare ? 'bg-surface-0' : 'bg-black ring-1 ring-white/10'"
      :style="bezelStyle"
      :data-orientation="frame.orientation"
      data-device-screen
    >
      <div
        ref="screen"
        class="relative flex h-full w-full items-center overflow-hidden bg-black"
        :style="screenStyle"
      >
        <slot />
      </div>
      <slot name="bezel" :radius="frame.outerRadius" />
    </div>
  </div>
</template>
