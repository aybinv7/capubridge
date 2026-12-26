import { defineStore } from "pinia";
import { ref, shallowRef } from "vue";
import { canWaitForPhone, explainSendError } from "@/lib/deviceSendErrors";
import { createSerialQueue } from "@/lib/serial-queue";
import { toast } from "@/lib/toast";
import { invokeCommand, listenEvent } from "@/runtime/ipc";
import { deliver, namesOf, sameDestination, type SendJob } from "@/stores/deviceSend.jobs";
import type {
  DeviceSendProgressEvent,
  DeviceSendReport,
  SendDestination,
} from "@/types/deviceSend.types";

const RESULT_STAYS_MS = 3200;

export type DeviceSend = { job: SendJob } & (
  | { phase: "sending"; sentBytes: number; totalBytes: number; stopping: boolean }
  /** A text has no report. */
  | { phase: "finished"; report: DeviceSendReport | null }
);

/** What is on its way to a phone, one drop at a time, and what waits for a phone to wake up. */
export const useDeviceSendStore = defineStore("deviceSend", () => {
  const current = shallowRef<DeviceSend | null>(null);
  const waiting = ref(0);
  const held = shallowRef<SendJob[]>([]);
  const lastArrival = shallowRef<{ serial: string } | null>(null);
  const queue = createSerialQueue();
  let listening: Promise<() => void> | null = null;

  function onProgress(progress: DeviceSendProgressEvent) {
    const send = current.value;
    if (send?.phase !== "sending" || send.job.id !== progress.id) return;
    current.value = { ...send, sentBytes: progress.sentBytes, totalBytes: progress.totalBytes };
  }

  /** Without progress the files still arrive, so a failure here only costs the ring. */
  async function listen() {
    listening ??= listenEvent("capubridge:device-send", onProgress);
    try {
      await listening;
    } catch (error) {
      listening = null;
      console.error("[device-send] progress will not show", error);
    }
  }

  function clearLater(id: string) {
    setTimeout(() => {
      if (current.value?.job.id === id && current.value.phase === "finished") current.value = null;
    }, RESULT_STAYS_MS);
  }

  function reportUnreadable({ unreadable, fileCount }: DeviceSendReport) {
    if (unreadable.length === 0) return;
    const title =
      fileCount === 1
        ? `${unreadable[0]} could not be read`
        : `${unreadable.length} of ${fileCount} files could not be read`;
    toast.warning(title, {
      description: "Another program may be using it, or you may not have access.",
    });
  }

  function reportFailure(job: SendJob, error: unknown) {
    const names = namesOf(job);
    const what =
      job.kind === "text" ? "The text" : names.length === 1 ? names[0] : `${names.length} items`;
    toast.error(`${what} did not reach the phone`, { description: explainSendError(error) });
  }

  async function run(job: SendJob) {
    waiting.value -= 1;
    current.value = { job, phase: "sending", sentBytes: 0, totalBytes: 0, stopping: false };
    await listen();
    try {
      const report = await deliver(job);
      current.value = { job, phase: "finished", report };
      clearLater(job.id);
      if (!report) return;
      if (report.sentCount > 0 && job.destination.kind === "adb") {
        lastArrival.value = { serial: job.destination.serial };
      }
      reportUnreadable(report);
    } catch (error) {
      current.value = null;
      if (job.destination.kind === "nearby" && canWaitForPhone(error)) {
        held.value = [...held.value, job];
        return;
      }
      reportFailure(job, error);
    }
  }

  function enqueue(job: SendJob): Promise<void> {
    waiting.value += 1;
    return queue.run(() => run(job));
  }

  function send(destination: SendDestination, paths: string[]): Promise<void> {
    if (paths.length === 0) return Promise.resolve();
    return enqueue({ id: crypto.randomUUID(), kind: "files", destination, paths });
  }

  function sendText(fingerprint: string, text: string): Promise<void> {
    const destination = { kind: "nearby", fingerprint } as const;
    return enqueue({ id: crypto.randomUUID(), kind: "text", destination, text });
  }

  /** Keeps files for a phone that may not be sent to yet. `resume` sends them. */
  function hold(destination: SendDestination, paths: string[]) {
    if (paths.length === 0) return;
    held.value = [...held.value, { id: crypto.randomUUID(), kind: "files", destination, paths }];
  }

  function takeHeld(destination: SendDestination): SendJob[] {
    const mine = held.value.filter((job) => sameDestination(job.destination, destination));
    if (mine.length > 0) held.value = held.value.filter((job) => !mine.includes(job));
    return mine;
  }

  /** Sends what waited for a phone, now that it answers. */
  async function resume(fingerprint: string) {
    await Promise.all(takeHeld({ kind: "nearby", fingerprint }).map(enqueue));
  }

  /** Forgets what waited for a phone. */
  function discardHeld(destination: SendDestination) {
    takeHeld(destination);
  }

  async function stop() {
    const active = current.value;
    if (active?.phase !== "sending" || active.stopping) return;
    current.value = { ...active, stopping: true };
    try {
      await invokeCommand("device_send_stop", { id: active.job.id });
    } catch (error) {
      toast.error("The send was not stopped", { description: String(error) });
    }
  }

  return { current, waiting, held, lastArrival, send, sendText, hold, resume, discardHeld, stop };
});
