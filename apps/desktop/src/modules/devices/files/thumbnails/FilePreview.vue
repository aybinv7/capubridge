<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { Play } from "lucide-vue-next";
import FileGlyph from "../FileGlyph.vue";
import type { DeviceFileListEntry } from "../filePaths";
import { clipLength } from "./clipLength";
import { previewRatio } from "./previewFrame";
import { useEntryThumbnail } from "./useEntryThumbnail";
import { useFullPicture } from "./useFullPicture";

const props = defineProps<{ entry: DeviceFileListEntry }>();

const emit = defineEmits<{ open: [] }>();

const { url: thumbnail, media } = useEntryThumbnail(() => props.entry);
const { url: picture, failed } = useFullPicture(() => props.entry);

const sharp = ref(false);
const undecodable = ref(false);
const video = computed(() => media.value?.kind === "video");
const ratio = computed(() => String(previewRatio(media.value)));

watch(picture, () => {
  sharp.value = false;
  undecodable.value = false;
});
</script>

<template>
  <button
    type="button"
    class="group/preview relative grid w-full shrink-0 cursor-pointer place-items-center overflow-hidden rounded-well bg-surface-cut shadow-cut outline-none focus-visible:ring-2 focus-visible:ring-ring"
    :style="{ aspectRatio: ratio }"
    :aria-label="video ? `Play ${props.entry.name}` : `Open ${props.entry.name}`"
    @click="emit('open')"
  >
    <img
      v-if="thumbnail"
      :src="thumbnail"
      alt=""
      draggable="false"
      class="absolute inset-0 size-full object-contain"
    />
    <img
      v-if="picture"
      :src="picture"
      alt=""
      draggable="false"
      class="absolute inset-0 size-full object-contain transition-opacity duration-200"
      :class="sharp ? 'opacity-100' : 'opacity-0'"
      @load="sharp = true"
      @error="undecodable = true"
    />
    <span
      v-if="!thumbnail && !sharp"
      class="flex flex-col items-center gap-2 text-2xs text-muted-foreground"
    >
      <FileGlyph :entry="props.entry" :size="32" />
      <span v-if="failed || undecodable">Preview could not be read</span>
    </span>
    <template v-if="video">
      <span
        class="absolute grid size-11 place-items-center rounded-full bg-black/60 text-white transition-transform duration-120 group-hover/preview:scale-105 motion-reduce:transition-none"
        aria-hidden="true"
      >
        <Play :size="18" class="translate-x-px fill-current" />
      </span>
      <span
        v-if="media?.durationMs"
        class="absolute right-2 bottom-2 rounded-[4px] bg-black/70 px-1.5 py-0.5 text-2xs text-white tabular-nums"
      >
        {{ clipLength(media.durationMs) }}
      </span>
    </template>
  </button>
</template>
