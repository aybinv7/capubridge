<script setup lang="ts">
import FileGlyph from "../FileGlyph.vue";
import type { DeviceFileListEntry } from "../filePaths";
import { clipLength } from "./clipLength";
import { useEntryThumbnail } from "./useEntryThumbnail";

const props = defineProps<{ entry: DeviceFileListEntry; variant: "row" | "tile" }>();

const { url, media } = useEntryThumbnail(() => props.entry);
</script>

<template>
  <span
    v-if="props.variant === 'row'"
    class="grid size-5 shrink-0 place-items-center overflow-hidden"
    :class="url && 'rounded-[4px] bg-surface-cut'"
    aria-hidden="true"
  >
    <img v-if="url" :src="url" alt="" draggable="false" class="size-full object-cover" />
    <FileGlyph v-else :entry="props.entry" />
  </span>
  <span v-else class="relative grid h-20 w-full place-items-center" aria-hidden="true">
    <Transition
      enter-active-class="transition-opacity duration-120"
      enter-from-class="opacity-0"
      mode="out-in"
    >
      <span v-if="url" class="relative inline-grid max-h-20 max-w-full">
        <img
          :src="url"
          alt=""
          draggable="false"
          class="max-h-20 max-w-full rounded-inner object-contain ring-1 ring-foreground/10"
        />
        <span
          v-if="media?.kind === 'video' && media.durationMs"
          class="absolute right-1 bottom-1 rounded-[4px] bg-black/70 px-1 text-2xs text-white tabular-nums"
        >
          {{ clipLength(media.durationMs) }}
        </span>
      </span>
      <FileGlyph v-else :entry="props.entry" :size="36" />
    </Transition>
  </span>
</template>
