import type { FeedbackUploadResult } from "@/runtime/ipc";
import { formatBytes } from "@/shared/format/numbers";

const DROPPED_NAMES: Readonly<Record<string, string>> = {
  "capubridge-log": "the log file",
  "capubridge-target-console": "the app console",
  "capubridge-failed-requests": "the failed requests",
};

/** The short reference a person quotes when following up: the session id's first block. */
export function reportReference(sessionId: string): string {
  return sessionId.split("-")[0] ?? sessionId;
}

/** What the "Report sent" toast says: where it went, its reference, and what had to be left out. */
export function sentDescription(result: FeedbackUploadResult): string {
  const where = result.host ? ` to ${result.host}` : "";
  const parts = [
    `Sent${where}, ${formatBytes(result.bytes)}. Reference ${reportReference(result.sessionId)}.`,
  ];
  const dropped = result.dropped.map((name) => DROPPED_NAMES[name] ?? name);
  if (dropped.length > 0) parts.push(`Left out to fit: ${dropped.join(", ")}.`);
  return parts.join(" ");
}
