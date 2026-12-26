import { invokeCommand } from "@/runtime/ipc";
import type { DeviceSendReport, SendDestination } from "@/types/deviceSend.types";

/** One thing to send. Only phones reached over Wi-Fi take text: over ADB it would need a tap. */
export type SendJob = { id: string } & (
  | { kind: "files"; destination: SendDestination; paths: string[] }
  | { kind: "text"; destination: Extract<SendDestination, { kind: "nearby" }>; text: string }
);

function nameOf(path: string): string {
  return path.split(/[\\/]/).findLast(Boolean) ?? path;
}

/** The names of what was dropped, as they are on this computer. */
export function namesOf(job: SendJob): string[] {
  return job.kind === "files" ? job.paths.map(nameOf) : [];
}

export function sameDestination(a: SendDestination, b: SendDestination | null): boolean {
  if (a.kind === "adb") return b?.kind === "adb" && a.serial === b.serial;
  return b?.kind === "nearby" && a.fingerprint === b.fingerprint;
}

/** Sends one job. A text has no report: it either arrived whole or this throws. */
export async function deliver(job: SendJob): Promise<DeviceSendReport | null> {
  if (job.kind === "text") {
    const { fingerprint } = job.destination;
    await invokeCommand("nearby_phone_send_text", { fingerprint, text: job.text });
    return null;
  }
  const { id, destination, paths } = job;
  if (destination.kind === "adb") {
    return invokeCommand("device_send_files", { id, serial: destination.serial, paths });
  }
  const { fingerprint } = destination;
  return invokeCommand("nearby_phone_send_files", { id, fingerprint, paths });
}
