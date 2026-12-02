import type { AppErrorRecord } from "@/lib/diagnostics/appErrors";
import type { Breadcrumb } from "@/lib/diagnostics/breadcrumbs";
import type { ReportKind, ReportedError } from "@/lib/diagnostics/reportRequests";
import type { FeedbackEnvironment } from "@/runtime/ipc";
import type { AttachmentKey } from "./reportKinds";
import type { ConsoleSection, DeviceFacts, FailedRequestsSection } from "./reportSections";

/** Everything a report can carry, read once when the dialog opens: the moment of the problem. */
export interface ReportSnapshot {
  takenAt: number;
  screen: { name: string; path: string };
  device: DeviceFacts;
  appErrors: AppErrorRecord[];
  steps: Breadcrumb[];
  console: ConsoleSection | null;
  failedRequests: FailedRequestsSection;
}

export interface ReportForm {
  kind: ReportKind;
  title: string;
  description: string;
  error: ReportedError | null;
}

export type Attachments = Record<AttachmentKey, boolean>;

/** Whether an attachment has anything to carry in this snapshot. */
export function attachmentAvailable(key: AttachmentKey, snapshot: ReportSnapshot): boolean {
  switch (key) {
    case "device":
      return snapshot.device.device !== null || snapshot.device.target !== null;
    case "appDiagnostics":
      return true;
    case "steps":
      return snapshot.steps.length > 0;
    case "console":
      return (
        snapshot.console !== null &&
        snapshot.console.lines.length + snapshot.console.exceptions.length > 0
      );
    case "failedRequests":
      return snapshot.failedRequests.total > 0;
  }
}

export function isAttached(
  key: AttachmentKey,
  attachments: Attachments,
  snapshot: ReportSnapshot,
): boolean {
  return attachments[key] && attachmentAvailable(key, snapshot);
}

/** The JSON files of a report; `report` always comes first and holds the person's own words. */
export function reportSections(
  form: ReportForm,
  environment: FeedbackEnvironment | null,
  snapshot: ReportSnapshot,
  attachments: Attachments,
): Record<string, unknown> {
  const attached = (key: AttachmentKey) => isAttached(key, attachments, snapshot);
  const sections: Record<string, unknown> = {
    report: {
      kind: form.kind,
      title: form.title.trim(),
      description: form.description.trim(),
      error: form.error,
      createdAt: new Date(snapshot.takenAt).toISOString(),
      screen: snapshot.screen,
      environment,
    },
  };
  if (attached("device")) sections.device = snapshot.device;
  if (attached("appDiagnostics")) sections["app-errors"] = snapshot.appErrors;
  if (attached("steps")) sections.steps = snapshot.steps;
  if (attached("console")) sections["target-console"] = snapshot.console;
  if (attached("failedRequests")) sections["failed-requests"] = snapshot.failedRequests;
  return sections;
}

export function canSubmit(form: ReportForm): boolean {
  return form.title.trim().length > 0 || form.description.trim().length > 0;
}
