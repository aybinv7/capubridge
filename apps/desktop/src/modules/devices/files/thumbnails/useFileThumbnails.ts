import { computed, inject, onScopeDispose, provide, watch, type InjectionKey, type Ref } from "vue";
import { useQuery } from "@tanstack/vue-query";
import { invokeCommand } from "@/runtime/ipc/client";
import { mimeFromName } from "@/shared/file-viewer/viewerKinds";
import type { MediaEntry, MediaRef } from "@/types/adb.types";
import { fileViewerKind, isPictureOrVideo } from "../fileKinds";
import { isFolderEntry, type DeviceFileListEntry } from "../filePaths";
import type { SearchScope } from "../filesView";
import { shrinkImage } from "./shrinkImage";
import { createThumbnailCache, type ThumbnailRequest } from "./thumbnailCache";
import { splitThumbnailFrames } from "./thumbnailFrames";

const BATCH_SIZE = 6;
const CONCURRENT_BATCHES = 2;
const KEPT_THUMBNAILS = 600;
const INDEX_STALE_MS = 60_000;
const SHRUNK_EDGE = 360;
const MAX_ORIGINAL_BYTES = 4 * 1024 * 1024;

type ThumbnailSource =
  | { from: "phone"; serial: string; dir: string; ref: MediaRef }
  | { from: "original"; serial: string; path: string; name: string; size: number };

interface FileThumbnailsOptions {
  serial: Ref<string>;
  dir: Ref<string>;
  scope: Ref<SearchScope>;
  entries: Ref<DeviceFileListEntry[]>;
}

async function readFromPhone(
  sources: Array<Extract<ThumbnailSource, { from: "phone" }>>,
): Promise<Array<Blob | null>> {
  const [first] = sources;
  if (!first) return [];
  const reply = await invokeCommand("adb_media_thumbnails", {
    serial: first.serial,
    path: first.dir,
    items: sources.map((source) => source.ref),
  });
  return splitThumbnailFrames(reply, sources.length).map((frame) =>
    frame ? new Blob([frame], { type: "image/jpeg" }) : null,
  );
}

async function readOriginal(
  source: Extract<ThumbnailSource, { from: "original" }>,
): Promise<Blob | null> {
  const bytes = await invokeCommand("adb_read_file_bytes", {
    serial: source.serial,
    path: source.path,
    maxBytes: source.size,
  });
  if (bytes.byteLength === 0) return null;
  return shrinkImage(new Blob([bytes], { type: mimeFromName(source.name) }), SHRUNK_EDGE);
}

async function readThumbnails(sources: ThumbnailSource[]): Promise<Array<Blob | null>> {
  const phone = sources.filter((source) => source.from === "phone");
  if (phone.length === sources.length) return readFromPhone(phone);
  return Promise.all(
    sources.map(async (source) => (source.from === "original" ? readOriginal(source) : null)),
  );
}

/**
 * Thumbnails for the open folder. Pictures and videos the phone has indexed use the thumbnail
 * Android keeps for them, a few kilobytes each. Small pictures it has not indexed (temporary and
 * hidden folders, search results) are read once and shrunk; anything else keeps its icon.
 */
function createFileThumbnails({ serial, dir, scope, entries }: FileThumbnailsOptions) {
  const cache = createThumbnailCache<ThumbnailSource>({
    read: readThumbnails,
    batchSize: BATCH_SIZE,
    concurrency: CONCURRENT_BATCHES,
    capacity: KEPT_THUMBNAILS,
    onError: (error) => console.warn("[files] thumbnails could not be read:", error),
  });
  const pictures = computed(() =>
    entries.value.filter((entry) => !isFolderEntry(entry) && isPictureOrVideo(entry)),
  );
  const index = useQuery({
    queryKey: computed(() => ["adb-media-index", serial.value, dir.value]),
    queryFn: () => invokeCommand("adb_media_index", { serial: serial.value, path: dir.value }),
    enabled: computed(
      () => !!serial.value && scope.value === "folder" && pictures.value.length > 0,
    ),
    staleTime: INDEX_STALE_MS,
    retry: false,
  });
  const indexed = computed(
    () => new Map((index.data.value ?? []).map((media) => [media.name, media])),
  );
  let askedFor = new Set<string>();

  function mediaOf(entry: DeviceFileListEntry): MediaEntry | null {
    return scope.value === "folder" ? (indexed.value.get(entry.name) ?? null) : null;
  }

  function requestFor(entry: DeviceFileListEntry): ThumbnailRequest<ThumbnailSource> | null {
    if (isFolderEntry(entry) || entry.noAccess || !isPictureOrVideo(entry)) return null;
    const version = `${serial.value}|${entry.path}|${entry.modified}|${entry.size}`;
    const media = mediaOf(entry);
    if (media) {
      return {
        key: `${version}|${media.id}`,
        group: `phone|${serial.value}|${dir.value}`,
        source: {
          from: "phone",
          serial: serial.value,
          dir: dir.value,
          ref: { id: media.id, kind: media.kind },
        },
      };
    }
    if (scope.value === "folder" && index.isLoading.value) return null;
    const readable =
      fileViewerKind(entry) === "image" && entry.size > 0 && entry.size <= MAX_ORIGINAL_BYTES;
    if (!readable) return null;
    return {
      key: `${version}|original`,
      group: `original|${entry.path}`,
      source: {
        from: "original",
        serial: serial.value,
        path: entry.path,
        name: entry.name,
        size: entry.size,
      },
    };
  }

  watch([pictures, index.dataUpdatedAt], ([list, updatedAt], [, previousUpdate]) => {
    if (!updatedAt || scope.value !== "folder") return;
    const missing = list.filter((entry) => !indexed.value.has(entry.name));
    const names = new Set(missing.map((entry) => entry.name));
    const appeared = missing.some((entry) => !askedFor.has(entry.name));
    askedFor = names;
    if (appeared && updatedAt === previousUpdate) void index.refetch();
  });

  onScopeDispose(cache.dispose);

  return { serial, cache, mediaOf, requestFor };
}

export type FileThumbnails = ReturnType<typeof createFileThumbnails>;

const FILE_THUMBNAILS: InjectionKey<FileThumbnails> = Symbol("file-thumbnails");

/** Owns the thumbnails of the Files tab and shares them with its list, grid and details. */
export function provideFileThumbnails(options: FileThumbnailsOptions): FileThumbnails {
  const thumbnails = createFileThumbnails(options);
  provide(FILE_THUMBNAILS, thumbnails);
  return thumbnails;
}

export function useFileThumbnails(): FileThumbnails {
  const thumbnails = inject(FILE_THUMBNAILS);
  if (!thumbnails) throw new Error("useFileThumbnails needs provideFileThumbnails above it");
  return thumbnails;
}
