<script setup lang="ts">
import { useId } from "vue";
import type { SharedKind } from "@/data/phoneShare";

defineProps<{ kind: SharedKind }>();

const sky = useId();
</script>

<template>
  <svg
    v-if="kind === 'picture'"
    viewBox="0 0 320 180"
    preserveAspectRatio="xMidYMid slice"
    class="block h-full w-full"
    aria-hidden="true"
  >
    <defs>
      <linearGradient :id="sky" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#f2ae7e" />
        <stop offset="0.55" stop-color="#d999a0" />
        <stop offset="1" stop-color="#a97b9c" />
      </linearGradient>
    </defs>
    <rect width="320" height="180" :fill="`url(#${sky})`" />
    <circle cx="186" cy="62" r="19" fill="#ffefc9" />
    <path d="M0 118c34-26 62-18 92-4s60-34 100-32 62 34 128 20v78H0z" fill="#94688e" />
    <path d="M0 140c40-24 78-22 116-8s86-22 128-10 52 14 76 8v50H0z" fill="#694d7d" />
    <path d="M0 162c46-20 96-6 140 0s112-20 180-8v26H0z" fill="#3a2f59" />
  </svg>

  <span v-else class="grid h-full w-full place-items-center bg-[#e9e6df] text-[#3b3936]">
    <svg
      viewBox="0 0 24 24"
      class="h-6 w-6"
      fill="none"
      stroke="currentColor"
      stroke-width="1.6"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <template v-if="kind === 'link'">
        <path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7L11.8 5.2" />
        <path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7" />
      </template>
      <template v-else>
        <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" />
        <path d="M14 3v5h5M9 13h6M9 17h4" />
      </template>
    </svg>
  </span>
</template>
