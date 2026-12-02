import type { IpcCommand } from "@/runtime/ipc/contracts/common";

/** Facts about this computer and this Capubridge build, with no path or user name in them. */
export interface FeedbackEnvironment {
  appVersion: string;
  os: string;
  osVersion: string | null;
  arch: string;
  webviewVersion: string | null;
  debugBuild: boolean;
}

export interface FeedbackReportInput {
  path: string;
  /** Markdown written as README.md, so the report reads well when the zip is opened. */
  summary: string;
  /** Each becomes `<name>.json`; `report` is required and never redacted. */
  sections: Record<string, unknown>;
  includeAppLog: boolean;
  redact: boolean;
}

export interface FeedbackSaveResult {
  path: string;
  bytes: number;
  appLogIncluded: boolean;
}

/** Where reports are sent; not configured in a build without `CAPUBRIDGE_REPORT_URL`. */
export interface FeedbackUploadTarget {
  configured: boolean;
  host: string | null;
  /** Why sending is off, in words the dialog can show; null when it is on. */
  reason: string | null;
}

export type FeedbackUploadInput = Omit<FeedbackReportInput, "path" | "summary">;

export interface FeedbackUploadResult {
  /** The Capuchoo session id: the report's reference. */
  sessionId: string;
  host: string | null;
  bytes: number;
  /** Optional parts left out so the report fits the server's limit. */
  dropped: string[];
}

export interface FeedbackCommandMap {
  feedback_environment: IpcCommand<undefined, FeedbackEnvironment>;
  feedback_save_report: IpcCommand<{ report: FeedbackReportInput }, FeedbackSaveResult>;
  feedback_upload_target: IpcCommand<undefined, FeedbackUploadTarget>;
  feedback_upload_report: IpcCommand<{ report: FeedbackUploadInput }, FeedbackUploadResult>;
}
