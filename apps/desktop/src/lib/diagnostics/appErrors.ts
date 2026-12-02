import { shallowRef } from "vue";
import { RingBuffer } from "@/lib/ring-buffer";
import { errorText } from "./errorText";

export type AppErrorSource = "vue" | "rejection" | "window" | "toast";

/** One error Capubridge itself hit, kept for a problem report. */
export interface AppErrorRecord {
  at: number;
  source: AppErrorSource;
  message: string;
  detail?: string;
  stack?: string;
}

const CAPACITY = 50;
const errors = new RingBuffer<AppErrorRecord>(CAPACITY);

/** How many errors were kept this session; reactive, for counts in the report dialog. */
export const appErrorCount = shallowRef(0);

export function recordAppError(source: AppErrorSource, error: unknown, detail?: string) {
  const { message, stack } = errorText(error);
  errors.pushAll([{ at: Date.now(), source, message, detail, stack }]);
  appErrorCount.value = errors.size;
}

/** The kept errors, oldest first. */
export function appErrorSnapshot(): AppErrorRecord[] {
  return errors.toArray();
}

export function clearAppErrors() {
  errors.clear();
  appErrorCount.value = 0;
}
