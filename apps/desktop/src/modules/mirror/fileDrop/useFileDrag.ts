import { onMounted, onUnmounted, shallowRef, type Ref } from "vue";
import { listenFileDrags, type DropPoint, type FileDragEvent } from "@/runtime/ipc";

/** Where dragged files are: not here, somewhere in the window, or over the target. */
export type DragPlace = "none" | "window" | "target";

function isInside(element: HTMLElement | null, point: DropPoint): boolean {
  if (!element) return false;
  const box = element.getBoundingClientRect();
  return point.x >= box.left && point.x <= box.right && point.y >= box.top && point.y <= box.bottom;
}

/** Follows files dragged in from the system and hands over the ones let go on `target`. */
export function useFileDrag(
  target: Readonly<Ref<HTMLElement | null>>,
  onDrop: (paths: string[], point: DropPoint) => void,
) {
  const place = shallowRef<DragPlace>("none");
  /** Until told otherwise: a target that appears during a drag hears no "enter". */
  let carriesFiles = true;
  let unlisten: (() => void) | null = null;
  let gone = false;

  function follow(event: FileDragEvent) {
    if (event.type === "enter") carriesFiles = event.paths.length > 0;
    if (event.type === "leave" || !carriesFiles) {
      place.value = "none";
      return;
    }
    const inside = isInside(target.value, event.point);
    if (event.type !== "drop") {
      place.value = inside ? "target" : "window";
      return;
    }
    carriesFiles = false;
    place.value = "none";
    if (inside && event.paths.length > 0) onDrop(event.paths, event.point);
  }

  onMounted(async () => {
    try {
      const stop = await listenFileDrags(follow);
      if (gone) stop();
      else unlisten = stop;
    } catch (error) {
      console.error("[file-drop] files cannot be dropped on the phone", error);
    }
  });

  onUnmounted(() => {
    gone = true;
    unlisten?.();
  });

  return { place };
}
