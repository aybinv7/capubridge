import { computed, watch } from "vue";
import type { DeviceFileListEntry } from "../filePaths";
import { useFileThumbnails } from "./useFileThumbnails";

/** The thumbnail of one entry, read while the calling component is mounted. */
export function useEntryThumbnail(entry: () => DeviceFileListEntry) {
  const thumbnails = useFileThumbnails();
  const request = computed(() => thumbnails.requestFor(entry()));
  const media = computed(() => thumbnails.mediaOf(entry()));
  const url = computed(() => {
    const key = request.value?.key;
    const state = key ? thumbnails.cache.state(key) : undefined;
    return state?.status === "ready" ? state.url : null;
  });

  watch(
    () => request.value?.key,
    (_key, _previous, onCleanup) => {
      const wanted = request.value;
      if (!wanted) return;
      thumbnails.cache.acquire(wanted);
      onCleanup(() => thumbnails.cache.release(wanted.key));
    },
    { immediate: true },
  );

  return { url, media };
}
