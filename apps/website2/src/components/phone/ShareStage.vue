<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef } from "vue";
import ThreadButton from "@/components/ui/ThreadButton.vue";
import { useReducedMotion } from "@/composables/useReducedMotion";
import { useSharedFlight } from "@/composables/useSharedFlight";
import { sharedThings, type SharedKind, type Side } from "@/data/phoneShare";
import ComputerCard, { type ComputerPhase } from "./ComputerCard.vue";
import PhoneBackdrop from "./PhoneBackdrop.vue";
import PhoneSheet, { type PhonePhase } from "./PhoneSheet.vue";
import SharedItem from "./SharedItem.vue";

/** A working picture of a share: one thing goes from the phone to the computer and back. */

const FIRST_SHARE_AFTER_MS = 900;

const stage = useTemplateRef<HTMLElement>("stage");
const traveller = useTemplateRef<HTMLElement>("traveller");
const light = useTemplateRef<SVGPathElement>("light");
const phone = useTemplateRef<InstanceType<typeof PhoneSheet>>("phone");
const computer = useTemplateRef<InstanceType<typeof ComputerCard>>("computer");

const kind = ref<SharedKind>("picture");
const side = ref<Side>("phone");
const moving = ref(false);
/** The thing on the phone came from the computer. */
const returned = ref(false);
/** The computer has a copy, whether or not the thing went back since. */
const kept = ref(false);

const { reduced } = useReducedMotion();

const thing = computed(
  () => sharedThings.find((candidate) => candidate.kind === kind.value) ?? sharedThings[0],
);

const phonePhase = computed<PhonePhase>(() => {
  if (side.value === "computer") return moving.value ? "sending" : "sent";
  if (moving.value) return "receiving";
  return returned.value ? "arrived" : "choosing";
});

const computerPhase = computed<ComputerPhase>(() => {
  if (side.value === "computer") return moving.value ? "receiving" : "arrived";
  if (moving.value) return "sending";
  return returned.value ? "sent" : "waiting";
});

const status = computed(() => {
  if (moving.value) return "";
  if (side.value === "computer") return `On the computer: ${thing.value.onComputer.title}`;
  return returned.value ? `On the phone: ${thing.value.onPhone.title}` : "";
});

function slotOf(which: Side): HTMLElement | null {
  return (which === "phone" ? phone.value?.slot : computer.value?.slot) ?? null;
}

const flight = useSharedFlight(stage, traveller, light, () => slotOf(side.value));
const { thread, tail } = flight;

let first: ReturnType<typeof setTimeout> | undefined;
let observer: IntersectionObserver | undefined;

function forgetFirst() {
  clearTimeout(first);
  observer?.disconnect();
}

async function send() {
  forgetFirst();
  if (moving.value) return;
  const from = flight.boxOf(slotOf(side.value));
  side.value = side.value === "phone" ? "computer" : "phone";
  returned.value = side.value === "phone";
  moving.value = true;
  await nextTick();
  const to = flight.boxOf(slotOf(side.value));
  if (from && to) await flight.fly(from, to);
  moving.value = false;
  if (side.value === "computer") kept.value = true;
  await nextTick();
  flight.rest();
}

async function choose(next: SharedKind) {
  forgetFirst();
  kind.value = next;
  if (side.value === "phone") {
    returned.value = false;
    kept.value = false;
  }
  await nextTick();
  flight.rest();
}

onMounted(() => {
  if (reduced.value || typeof IntersectionObserver === "undefined" || !stage.value) return;
  observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      observer?.disconnect();
      first = setTimeout(() => void send(), FIRST_SHARE_AFTER_MS);
    },
    { threshold: 0.6 },
  );
  observer.observe(stage.value);
});

onBeforeUnmount(forgetFirst);
</script>

<template>
  <div class="overflow-hidden rounded-lg border border-[var(--rule-strong)] bg-[var(--surface-1)]">
    <div
      ref="stage"
      class="relative grid grid-rows-[22rem_16rem] overflow-hidden md:h-[29rem] md:grid-cols-[minmax(0,0.8fr)_minmax(0,1fr)] md:grid-rows-1"
      aria-hidden="true"
    >
      <div class="phone-side relative overflow-hidden">
        <div class="phone absolute bottom-7 left-1/2 top-0 w-[18.5rem] -translate-x-1/2">
          <PhoneBackdrop :kind="kind" class="phone-screen" />
          <PhoneSheet ref="phone" :thing="thing" :phase="phonePhase" @send="send" />
        </div>
      </div>

      <div class="relative overflow-hidden">
        <div
          class="absolute bottom-0 left-4 right-0 top-4 flex flex-col rounded-tl-xl border-l border-t border-[var(--rule-strong)] bg-[var(--surface-0)] md:left-0 md:top-14"
        >
          <div
            class="flex h-9 shrink-0 items-center gap-1.5 border-b border-[var(--rule)] px-4 text-[12px] text-[var(--ink-3)]"
          >
            <span class="h-2 w-2 rounded-full bg-white/15" />
            <span class="h-2 w-2 rounded-full bg-white/10" />
            <span class="h-2 w-2 rounded-full bg-white/10" />
            <span class="ml-2">Capubridge</span>
          </div>
          <div class="flex flex-1 items-center justify-center px-4 pt-4 md:px-10">
            <ComputerCard ref="computer" :thing="thing" :phase="computerPhase" :kept="kept" />
          </div>
        </div>
      </div>

      <svg class="pointer-events-none absolute inset-0 h-full w-full overflow-visible">
        <path
          ref="light"
          class="light"
          :d="thread"
          pathLength="1"
          :stroke-dasharray="`${tail} 1`"
        />
      </svg>

      <div ref="traveller" class="traveller">
        <SharedItem :kind="kind" />
      </div>
    </div>

    <div
      class="flex flex-col gap-4 border-t border-[var(--rule)] bg-[var(--surface-0)] p-4 sm:flex-row sm:items-center sm:justify-between md:px-6"
    >
      <div class="flex gap-1" role="group" aria-label="What to share">
        <button
          v-for="candidate in sharedThings"
          :key="candidate.kind"
          type="button"
          class="kind rounded-md px-4 py-2.5 text-[14px] font-medium"
          :aria-pressed="candidate.kind === kind"
          :disabled="moving"
          @click="choose(candidate.kind)"
        >
          {{ candidate.label }}
        </button>
      </div>
      <ThreadButton :aria-disabled="moving" class="justify-center" @click="send">
        {{ side === "phone" ? "Send to the computer" : "Send back to the phone" }}
      </ThreadButton>
      <p class="sr-only" aria-live="polite">{{ status }}</p>
    </div>
  </div>
</template>

<style scoped>
.phone-side {
  background: radial-gradient(90% 80% at 50% 100%, rgba(232, 118, 90, 0.16), transparent 72%);
}

.phone {
  border: 7px solid #050608;
  border-top: 0;
  border-radius: 0 0 44px 44px;
  background: linear-gradient(180deg, #1c1a2b, #3a2c47 58%, #6a4351);
  box-shadow:
    0 0 0 1px rgba(226, 232, 244, 0.16),
    0 40px 70px -30px rgba(0, 0, 0, 0.8);
}

.phone-screen {
  border-radius: 0 0 37px 37px;
}

.traveller {
  position: absolute;
  top: 0;
  left: 0;
  overflow: hidden;
  border-radius: 14px;
  contain: strict;
  pointer-events: none;
  will-change: transform;
}

.light {
  fill: none;
  opacity: 0;
  stroke: var(--accent);
  stroke-linecap: round;
  stroke-width: 2;
}

.kind {
  color: var(--ink-2);
  transition:
    background-color 180ms ease,
    color 180ms ease;
}

.kind:hover {
  color: var(--ink-0);
}

.kind[aria-pressed="true"] {
  background: var(--surface-2);
  color: var(--ink-0);
}
</style>
