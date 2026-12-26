import { namesOf, type SendJob } from "@/stores/deviceSend.jobs";
import type { DeviceSend } from "@/stores/deviceSend.store";

/** A sentence around a file name, so that a long name is cut and the rest is not. */
export interface DropLine {
  before: string;
  name: string;
  after: string;
}

/** Whether a phone can take a drop: at once, when it wakes up, once allowed, or not at all. */
export type DropReadiness = "ready" | "asleep" | "needsAllow" | "missing";

const INVITATIONS: Record<DropReadiness, string> = {
  ready: "Let go to send to Downloads",
  asleep: "Let go, it waits for the phone",
  needsAllow: "Let go, it waits for your Allow",
  missing: "Connect the phone to send files",
};

function line(before: string, name = "", after = ""): DropLine {
  return { before, name, after };
}

export function invitation(readiness: DropReadiness): DropLine {
  return line(INVITATIONS[readiness]);
}

function finishedLine({ report }: Extract<DeviceSend, { phase: "finished" }>): DropLine {
  if (!report) return line("Copied on the phone, ready to paste");
  const { stopped, sentCount, fileCount, names } = report;
  if (stopped) {
    return line(
      sentCount === 0 ? "Stopped, nothing was sent" : `Stopped, ${sentCount} of ${fileCount} sent`,
    );
  }
  if (sentCount === 0) return line("Nothing was sent");
  if (sentCount < fileCount) return line(`${sentCount} of ${fileCount} files are in Downloads`);
  const [only] = names;
  if (names.length === 1 && only) return line("", only, "is in Downloads");
  return line(`${names.length} items are in Downloads`);
}

export function describeSend(send: DeviceSend, waiting: number): DropLine {
  if (send.phase === "finished") return finishedLine(send);
  if (send.stopping) return line("Stopping");
  const after = waiting > 0 ? `and ${waiting} more` : "";
  if (send.job.kind === "text") return line("Sending what you copied", "", after);
  const dropped = namesOf(send.job);
  const [only] = dropped;
  if (dropped.length === 1 && only) return line("Sending", only, after);
  return line(`Sending ${dropped.length} items`, "", after);
}

/** What waits for the phone to wake up, or `null` when nothing does. */
export function describeHeld(jobs: SendJob[]): DropLine | null {
  if (jobs.length === 0) return null;
  const names = jobs.flatMap(namesOf);
  const texts = jobs.filter((job) => job.kind === "text").length;
  const [only] = names;
  if (names.length + texts > 1) return line(`${names.length + texts} items are waiting`);
  return only ? line("", only, "is waiting") : line("What you copied is waiting");
}
