import type { FeedbackEnvironment } from "@/runtime/ipc";
import type { AttachmentKey } from "./reportKinds";
import { attachmentAvailable, type ReportSnapshot } from "./reportModel";

export interface AttachmentRow {
  key: AttachmentKey;
  title: string;
  detail: string;
  available: boolean;
}

function plural(count: number, one: string, many = `${one}s`): string {
  return `${count} ${count === 1 ? one : many}`;
}

/** The always-included line: the build and system a report was written on. */
export function environmentDetail(
  environment: FeedbackEnvironment | null,
  error: string | null,
): string {
  if (environment) {
    return [
      `Capubridge ${environment.appVersion}`,
      environment.osVersion ?? environment.os,
      environment.webviewVersion ? `WebView2 ${environment.webviewVersion}` : null,
    ]
      .filter(Boolean)
      .join(" · ");
  }
  return error ? "Version only: the system could not be read" : "Reading…";
}

function deviceDetail(snapshot: ReportSnapshot): string {
  const { device, target } = snapshot.device;
  const parts = [
    device?.model,
    device?.androidVersion ? `Android ${device.androidVersion}` : null,
    target?.packageName,
  ].filter(Boolean);
  return parts.length ? parts.join(" · ") : "No device connected";
}

function consoleDetail(snapshot: ReportSnapshot): string {
  if (!snapshot.console) return "No app connected";
  const { lines, exceptions } = snapshot.console;
  if (lines.length + exceptions.length === 0) return "Nothing logged yet";
  const errors = lines.filter((line) => line.level === "error").length + exceptions.length;
  return `Last ${plural(lines.length, "line")}, ${plural(errors, "error")}`;
}

/** What each optional attachment would carry right now, for the dialog's checklist. */
export function attachmentRows(snapshot: ReportSnapshot): AttachmentRow[] {
  const available = (key: AttachmentKey) => attachmentAvailable(key, snapshot);
  const errors = snapshot.appErrors.length;
  return [
    {
      key: "device",
      title: "Device and app",
      detail: deviceDetail(snapshot),
      available: available("device"),
    },
    {
      key: "appDiagnostics",
      title: "Capubridge errors and log",
      detail: errors ? `${plural(errors, "error")} this session, log file` : "No errors, log file",
      available: available("appDiagnostics"),
    },
    {
      key: "steps",
      title: "Recent steps",
      detail: snapshot.steps.length ? plural(snapshot.steps.length, "step") : "None yet",
      available: available("steps"),
    },
    {
      key: "console",
      title: "App console",
      detail: consoleDetail(snapshot),
      available: available("console"),
    },
    {
      key: "failedRequests",
      title: "Failed requests",
      detail: snapshot.failedRequests.total
        ? `${snapshot.failedRequests.total}, without headers or bodies`
        : "None",
      available: available("failedRequests"),
    },
  ];
}
