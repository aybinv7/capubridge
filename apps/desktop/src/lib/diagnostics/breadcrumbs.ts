import { RingBuffer } from "@/lib/ring-buffer";

export type BreadcrumbKind = "screen" | "command";

/** One step the person took in Capubridge, so a report shows how they got there. */
export interface Breadcrumb {
  at: number;
  kind: BreadcrumbKind;
  label: string;
}

const CAPACITY = 40;
const steps = new RingBuffer<Breadcrumb>(CAPACITY);

export function recordBreadcrumb(kind: BreadcrumbKind, label: string) {
  const last = steps.last();
  if (last && last.kind === kind && last.label === label) return;
  steps.pushAll([{ at: Date.now(), kind, label }]);
}

/** The kept steps, oldest first. */
export function breadcrumbSnapshot(): Breadcrumb[] {
  return steps.toArray();
}
