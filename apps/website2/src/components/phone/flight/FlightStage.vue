<script setup lang="ts">
import { computed, ref, useTemplateRef } from "vue";
import { useElementHeight } from "@/composables/useElementHeight";
import { useReducedMotion } from "@/composables/useReducedMotion";
import { useScrollSequence } from "@/composables/useScrollSequence";
import { FLIGHT_END, FLIGHT_START } from "@/lib/phoneScene/timeline";
import FlightCanvas from "./FlightCanvas.vue";

const LEAVING_FROM = 0.9;
const STILL_FADE = 0.4;
const HEADLINE_GAP = 12;

const track = useTemplateRef<HTMLElement>("track");
const headline = useTemplateRef<HTMLElement>("headline");
const { height: headlineHeight } = useElementHeight(headline);
const { progress: scrolled } = useScrollSequence(track);
const { reduced } = useReducedMotion();
const failed = ref(false);

const still = computed(() => reduced.value || failed.value);
const progress = computed(() => (still.value ? 1 : scrolled.value));
const arrived = computed(() => progress.value > FLIGHT_END - 0.04);
const leaving = computed(() =>
  still.value ? STILL_FADE : Math.max(0, (progress.value - LEAVING_FROM) / (1 - LEAVING_FROM)),
);
const flying = computed(() => progress.value > FLIGHT_START && !arrived.value);
</script>

<template>
  <div ref="track" class="relative" :class="still ? 'h-svh min-h-[20rem]' : 'h-[340svh]'">
    <div class="sticky top-0 h-svh min-h-[20rem] overflow-hidden">
      <div
        ref="headline"
        :class="{ 'z-10': failed }"
        class="headline absolute inset-x-0 top-0 flex flex-col items-center px-5 text-center"
      >
        <h2
          class="font-[var(--font-display)] font-semibold leading-[0.98] tracking-[-0.038em] text-[var(--ink-0)]"
        >
          <span class="line block" :class="{ 'is-past': flying || arrived }">
            Share it on your phone.
          </span>
          <span class="line block" :class="{ 'is-ahead': !arrived }">
            It lands on your computer.
          </span>
        </h2>
        <p class="sr-only">
          A picture on a phone is sent to “Office PC” with Capubridge. It flies across the desk and
          opens on the laptop, where Capubridge says “Picture copied”.
        </p>
      </div>

      <FlightCanvas
        v-if="!failed"
        class="absolute inset-0"
        :progress="progress"
        :still="reduced"
        :headroom="headlineHeight + HEADLINE_GAP"
        @failed="failed = true"
      />
      <picture v-else>
        <source media="(max-aspect-ratio: 6/5)" srcset="/phone-scene/tall-still.webp" />
        <img
          src="/phone-scene/wide-still.webp"
          alt=""
          class="absolute inset-0 h-full w-full object-cover object-bottom"
        />
      </picture>

      <div
        class="pointer-events-none absolute inset-x-0 bottom-0 h-[26svh] bg-[linear-gradient(180deg,transparent,var(--background))]"
        :style="{ opacity: leaving }"
        aria-hidden="true"
      />
    </div>
  </div>
</template>

<style scoped>
.headline {
  padding-top: max(5.25rem, 10.5svh);
  font-size: min(10.7vw, 7.4svh);
}

@media (min-width: 48rem) {
  .headline {
    font-size: clamp(3rem, min(5.6vw, 9.2svh), 6.5rem);
  }
}

@media (max-height: 30rem) and (orientation: landscape) {
  .headline {
    padding-top: 3.75rem;
    font-size: min(5.2vw, 8.6svh);
  }
}

.line {
  transition: opacity 600ms cubic-bezier(0.22, 1, 0.36, 1);
}

.is-ahead {
  opacity: 0.34;
}

.is-past {
  opacity: 0.34;
}
</style>
