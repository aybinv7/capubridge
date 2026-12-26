<script setup lang="ts">
import { computed, type Component } from "vue";
import { File, FileText, Film, Image, Link2, Music, Type } from "lucide-vue-next";
import type { SharedFileKind } from "@/types/nearbyShare.types";
import type { ShareCard } from "./shareCards";
import { sharedLink } from "./shareCopy";

/** What is being shared, at a glance: the picture itself, or an icon for the kind of thing. */
const props = defineProps<{ card: ShareCard }>();

const KIND_ICON: Record<SharedFileKind, Component> = {
  picture: Image,
  video: Film,
  audio: Music,
  text: FileText,
  other: File,
};

const pictures = computed(() =>
  props.card.phase === "arrived"
    ? props.card.arrived.flatMap((file) => (file.thumbnail ? [file.thumbnail] : []))
    : [],
);
const icon = computed(() => {
  if (props.card.text !== null) return sharedLink(props.card.text) ? Link2 : Type;
  return KIND_ICON[props.card.files[0]?.kind ?? "other"];
});
</script>

<template>
  <div class="relative size-14 shrink-0" aria-hidden="true">
    <template v-if="pictures.length">
      <img
        v-for="(picture, index) in pictures.toReversed()"
        :key="index"
        :src="picture"
        alt=""
        draggable="false"
        class="absolute inset-0 size-full rounded-control object-cover ring-1 ring-foreground/10"
        :style="{
          transform: `rotate(${(pictures.length - 1 - index) * 5}deg) scale(${1 - (pictures.length - 1 - index) * 0.06})`,
        }"
      />
    </template>
    <div
      v-else
      class="grid size-full place-items-center rounded-control bg-surface-cut text-muted-foreground shadow-cut"
    >
      <component :is="icon" :size="18" :stroke-width="1.6" />
    </div>
  </div>
</template>
