import { onScopeDispose, ref, shallowRef, watch } from "vue";
import { invokeCommand } from "@/runtime/ipc/client";
import { useObjectUrl } from "@/shared/code-viewer/useObjectUrl";
import { READ_CAPS, isKnownSize } from "@/shared/file-viewer/readPlan";
import { mimeFromName } from "@/shared/file-viewer/viewerKinds";
import { fileViewerKind } from "../fileKinds";
import type { DeviceFileListEntry } from "../filePaths";
import { useFileThumbnails } from "./useFileThumbnails";

const SETTLE_MS = 180;

/**
 * The selected picture at full quality, replacing its thumbnail once it has arrived. The read
 * waits for the selection to settle, so moving through a folder with the arrow keys does not pull
 * every photo, and a reply for a file that is no longer selected is dropped.
 */
export function useFullPicture(entry: () => DeviceFileListEntry) {
  const { serial } = useFileThumbnails();
  const picture = shallowRef<Blob | null>(null);
  const failed = ref(false);
  const url = useObjectUrl(picture);
  let requestId = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function load(target: DeviceFileListEntry, id: number) {
    try {
      const bytes = await invokeCommand("adb_read_file_bytes", {
        serial: serial.value,
        path: target.path,
        maxBytes: target.size,
      });
      if (id !== requestId) return;
      picture.value = new Blob([bytes], { type: mimeFromName(target.name) });
    } catch (error) {
      if (id !== requestId) return;
      failed.value = true;
      console.warn("[files] the preview could not be read:", error);
    }
  }

  function cancel() {
    requestId += 1;
    clearTimeout(timer);
  }

  watch(
    () => `${serial.value}|${entry().path}|${entry().modified}|${entry().size}`,
    () => {
      cancel();
      picture.value = null;
      failed.value = false;
      const target = entry();
      const readable =
        fileViewerKind(target) === "image" &&
        !target.noAccess &&
        isKnownSize(target.size) &&
        target.size <= READ_CAPS.image;
      if (!readable) return;
      const id = requestId;
      timer = setTimeout(() => void load(target, id), SETTLE_MS);
    },
    { immediate: true },
  );

  onScopeDispose(cancel);

  return { url, failed };
}
