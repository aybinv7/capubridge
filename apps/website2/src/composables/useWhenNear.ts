import { onBeforeUnmount, onMounted, type Ref } from "vue";

/**
 * Calls back once, when the target comes within `margin` of the window. Meant for
 * loading something heavy just before it is needed instead of with the page.
 */
export function useWhenNear(
  target: Ref<HTMLElement | null>,
  onNear: () => void,
  margin = "120% 0px 120% 0px",
) {
  let observer: IntersectionObserver | undefined;

  onMounted(() => {
    if (!target.value) return;
    if (typeof IntersectionObserver === "undefined") {
      onNear();
      return;
    }
    observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer?.disconnect();
        onNear();
      },
      { rootMargin: margin },
    );
    observer.observe(target.value);
  });

  onBeforeUnmount(() => observer?.disconnect());
}
