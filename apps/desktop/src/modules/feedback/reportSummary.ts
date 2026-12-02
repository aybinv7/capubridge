import type { FeedbackEnvironment } from "@/runtime/ipc";
import { reportKind } from "./reportKinds";
import { isAttached, type Attachments, type ReportForm, type ReportSnapshot } from "./reportModel";

const RECENT_ERRORS = 5;

const ATTACHMENT_NAMES = {
  device: "device and app",
  appDiagnostics: "Capubridge errors and log",
  steps: "recent steps",
  console: "app console",
  failedRequests: "failed requests",
} as const;

function cell(text: string): string {
  return text.replaceAll("|", "\\|").replaceAll("\n", " ");
}

function quote(text: string): string {
  return text
    .split("\n")
    .map((line) => `> ${line}`)
    .join("\n");
}

function systemLine(environment: FeedbackEnvironment): string {
  return [environment.osVersion ?? environment.os, environment.arch].join(" · ");
}

function deviceLine(snapshot: ReportSnapshot): string | null {
  const device = snapshot.device.device;
  if (!device) return null;
  const android = device.androidVersion ? `Android ${device.androidVersion}` : null;
  const api = device.apiLevel ? `API ${device.apiLevel}` : null;
  return [device.model, android, api, device.kind].filter(Boolean).join(" · ");
}

/**
 * The report as Markdown: what the person wrote, the facts that matter first, and which
 * files are attached. Saved as README.md and copied as "Copy summary".
 */
export function reportSummary(
  form: ReportForm,
  environment: FeedbackEnvironment | null,
  snapshot: ReportSnapshot,
  attachments: Attachments,
): string {
  const kind = reportKind(form.kind);
  const title = form.title.trim() || "(no title)";
  const parts = [`# ${kind.label}: ${title}`];

  const description = form.description.trim();
  if (description) parts.push(description);
  if (form.error) {
    parts.push(
      quote([`About this error: ${form.error.title}`, form.error.detail ?? ""].join("\n").trim()),
    );
  }

  const rows: Array<[string, string]> = [];
  if (environment) {
    rows.push([
      "Capubridge",
      `${environment.appVersion}${environment.debugBuild ? " (development build)" : ""}`,
    ]);
    rows.push(["System", systemLine(environment)]);
    if (environment.webviewVersion) rows.push(["WebView2", environment.webviewVersion]);
  }
  const device = deviceLine(snapshot);
  if (device && isAttached("device", attachments, snapshot)) rows.push(["Device", device]);
  const target = snapshot.device.target;
  if (target?.packageName && isAttached("device", attachments, snapshot)) {
    rows.push(["App", target.packageName]);
  }
  rows.push(["Screen", snapshot.screen.name]);
  rows.push(["When", new Date(snapshot.takenAt).toISOString()]);
  parts.push(
    ["| | |", "| --- | --- |", ...rows.map(([k, v]) => `| ${k} | ${cell(v)} |`)].join("\n"),
  );

  if (isAttached("appDiagnostics", attachments, snapshot) && snapshot.appErrors.length > 0) {
    const recent = snapshot.appErrors.slice(-RECENT_ERRORS).reverse();
    parts.push(
      [
        `Recent Capubridge errors (${snapshot.appErrors.length} this session):`,
        ...recent.map((e) => `- ${cell(e.message)}`),
      ].join("\n"),
    );
  }

  const attached = (Object.keys(ATTACHMENT_NAMES) as Array<keyof typeof ATTACHMENT_NAMES>)
    .filter((key) => isAttached(key, attachments, snapshot))
    .map((key) => ATTACHMENT_NAMES[key]);
  parts.push(`Attached: ${attached.length ? attached.join(", ") : "no context"}.`);

  return `${parts.join("\n\n")}\n`;
}

/** A file name that sorts by date and says what the report is. */
export function reportFileName(form: ReportForm, at: Date): string {
  const pad = (value: number) => String(value).padStart(2, "0");
  const stamp = `${at.getFullYear()}${pad(at.getMonth() + 1)}${pad(at.getDate())}-${pad(at.getHours())}${pad(at.getMinutes())}`;
  return `capubridge-${form.kind}-${stamp}.zip`;
}
