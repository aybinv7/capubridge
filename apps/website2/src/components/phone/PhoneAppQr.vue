<script setup lang="ts">
import { phoneAppQr } from "@/data/phoneAppQr";

const QUIET_ZONE = 4;
const side = phoneAppQr.size + QUIET_ZONE * 2;
</script>

<template>
  <svg
    :viewBox="`${-QUIET_ZONE} ${-QUIET_ZONE} ${side} ${side}`"
    role="img"
    aria-label="QR code to download Capubridge for Android"
    shape-rendering="crispEdges"
    class="block rounded-lg"
  >
    <rect :x="-QUIET_ZONE" :y="-QUIET_ZONE" width="100%" height="100%" fill="#fff" />
    <path :d="phoneAppQr.path" fill="#000" />
  </svg>
</template>
