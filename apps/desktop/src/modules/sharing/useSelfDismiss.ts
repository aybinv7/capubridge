import { onUnmounted, watch, type Ref } from "vue";
import { useWindowFocus } from "@vueuse/core";

const READING_TIME_MS = 9000;

/**
 * Calls `dismiss` once the card had its time on screen. The clock only runs while the window
 * has focus and the pointer is elsewhere, so what arrives while the person is on the phone is
 * still there when they come back.
 */
export function useSelfDismiss(finished: Ref<boolean>, held: Ref<boolean>, dismiss: () => void) {
  const focused = useWindowFocus();
  let left = READING_TIME_MS;
  let startedAt = 0;
  let timer: ReturnType<typeof setTimeout> | null = null;

  function pause() {
    if (timer === null) return;
    clearTimeout(timer);
    timer = null;
    left = Math.max(1500, left - (performance.now() - startedAt));
  }

  watch(
    () => finished.value && focused.value && !held.value,
    (running) => {
      pause();
      if (!running) return;
      startedAt = performance.now();
      timer = setTimeout(dismiss, left);
    },
    { immediate: true },
  );

  onUnmounted(pause);
}
