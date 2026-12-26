<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef } from "vue";
import { COMPUTER_NAME, type SharedThing } from "@/data/phoneShare";

export type PhonePhase = "choosing" | "sending" | "sent" | "receiving" | "arrived";

const props = defineProps<{ thing: SharedThing; phase: PhonePhase }>();
const emit = defineEmits<{ send: [] }>();

const slot = useTemplateRef<HTMLElement>("slot");
const content = useTemplateRef<HTMLElement>("content");
const height = ref(0);

const incoming = computed(() => props.phase === "receiving" || props.phase === "arrived");
const large = computed(() => incoming.value && props.thing.kind === "picture");

const title = computed(() => {
  switch (props.phase) {
    case "choosing":
      return "Send to";
    case "sending":
      return `Sending to ${COMPUTER_NAME}`;
    case "sent":
      return `Sent to ${COMPUTER_NAME}`;
    case "receiving":
      return `Receiving from ${COMPUTER_NAME}`;
    case "arrived":
      return props.thing.onPhone.title;
  }
});

const detail = computed(() => {
  if (props.phase === "choosing") return "Next time it goes there by itself";
  if (props.phase === "sending") return "Accept it on the computer if it asks";
  return props.phase === "sent" ? null : props.thing.onPhone.detail;
});

let observer: ResizeObserver | undefined;

onMounted(() => {
  const element = content.value;
  if (!element) return;
  height.value = element.offsetHeight;
  if (typeof ResizeObserver === "undefined") return;
  observer = new ResizeObserver(() => {
    height.value = element.offsetHeight;
  });
  observer.observe(element);
});

onBeforeUnmount(() => observer?.disconnect());

defineExpose({ slot });
</script>

<template>
  <div class="sheet-host absolute inset-x-2 bottom-2">
    <div class="sheet-back" :style="{ height: height ? `${height}px` : '100%' }" />

    <div ref="content" class="relative flex flex-col gap-3 p-4 text-[#1b1b19]">
      <div class="flex items-center gap-3.5">
        <span
          v-if="!large"
          ref="slot"
          class="grid h-[52px] w-[52px] shrink-0 place-items-center rounded-[14px] bg-[#efefec]"
        >
          <svg
            v-if="phase === 'sent'"
            viewBox="0 0 24 24"
            class="sheet-in h-5 w-5"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="m5 12.5 4.5 4.5L19 7.5" />
          </svg>
        </span>
        <span :key="phase" class="sheet-in flex min-w-0 flex-col gap-0.5">
          <span class="text-[15px] font-medium leading-tight">{{ title }}</span>
          <span v-if="detail" class="truncate text-[12.5px] leading-snug text-[#63635e]">
            {{ detail }}
          </span>
        </span>
      </div>

      <span
        v-if="large"
        ref="slot"
        class="block aspect-[16/9] w-full rounded-[14px] bg-[#efefec]"
      />

      <template v-if="phase === 'choosing'">
        <button
          type="button"
          tabindex="-1"
          class="sheet-in flex cursor-pointer items-center gap-3 rounded-[14px] bg-[#efefec] px-4 py-3 text-left text-[14px] transition-colors hover:bg-[#e5e5e1]"
          @click="emit('send')"
        >
          <svg
            viewBox="0 0 24 24"
            class="h-[18px] w-[18px] text-[#63635e]"
            fill="none"
            stroke="currentColor"
            stroke-width="1.7"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <rect x="3" y="4" width="18" height="12" rx="2" />
            <path d="M8 20h8M12 16v4" />
          </svg>
          {{ COMPUTER_NAME }}
        </button>
        <span class="rounded-[14px] bg-[#efefec] py-2.5 text-center text-[13px] font-medium">
          Cancel
        </span>
      </template>

      <span
        v-if="incoming"
        class="rounded-[14px] bg-[#efefec] py-2.5 text-center text-[13px] font-medium"
      >
        {{ phase === "arrived" ? thing.onPhone.action : "Stop" }}
      </span>
    </div>
  </div>
</template>

<style scoped>
/*
 * The paper is a layer of its own behind the content: the content takes its new
 * size at once, so a flight can aim at the final slot, while the paper follows.
 */
.sheet-back {
  position: absolute;
  right: 0;
  bottom: 0;
  left: 0;
  border-radius: 26px;
  background: #fcfcfb;
  transition: height 420ms cubic-bezier(0.22, 1, 0.36, 1);
}

.sheet-in {
  animation: sheet-in 320ms ease both;
}

@keyframes sheet-in {
  from {
    opacity: 0;
  }
}
</style>
