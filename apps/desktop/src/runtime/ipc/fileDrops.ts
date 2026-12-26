import { getCurrentWebview } from "@tauri-apps/api/webview";
import { normalizeIpcError } from "@/runtime/ipc/error";

/** A point in CSS pixels, as `getBoundingClientRect` measures. */
export interface DropPoint {
  x: number;
  y: number;
}

export type FileDragEvent =
  | { type: "enter"; paths: string[]; point: DropPoint }
  | { type: "over"; point: DropPoint }
  | { type: "drop"; paths: string[]; point: DropPoint }
  | { type: "leave" };

/**
 * Files dragged into this view from Explorer or Finder. The system handles these before the
 * page does, so the page's own drag events never fire for them, and only these carry paths.
 */
export async function listenFileDrags(
  onEvent: (event: FileDragEvent) => void,
): Promise<() => void> {
  try {
    return await getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === "leave") {
        onEvent({ type: "leave" });
        return;
      }
      const point = payload.position.toLogical(window.devicePixelRatio);
      const at = { x: point.x, y: point.y };
      if (payload.type === "over") onEvent({ type: "over", point: at });
      else onEvent({ type: payload.type, paths: payload.paths, point: at });
    });
  } catch (cause) {
    throw normalizeIpcError(cause, { operation: "listen", name: "file-drags" });
  }
}
