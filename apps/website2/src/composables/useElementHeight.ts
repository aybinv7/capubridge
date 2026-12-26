import { onBeforeUnmount, onMounted, readonly, ref, type Ref } from "vue";

/** The current height of an element in pixels, padding included. */
export function useElementHeight(target: Ref<HTMLElement | null>) {
  const height = ref(0);
  let observer: ResizeObserver | undefined;

  const measure = () => {
    height.value = target.value?.offsetHeight ?? 0;
  };

  onMounted(() => {
    measure();
    if (!target.value || typeof ResizeObserver === "undefined") return;
    observer = new ResizeObserver(measure);
    observer.observe(target.value, { box: "border-box" });
  });

  onBeforeUnmount(() => observer?.disconnect());

  return { height: readonly(height) };
}
