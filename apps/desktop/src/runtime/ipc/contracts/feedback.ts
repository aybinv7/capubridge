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

export interface FeedbackCommandMap {
  feedback_environment: IpcCommand<undefined, FeedbackEnvironment>;
  feedback_save_report: IpcCommand<{ report: FeedbackReportInput }, FeedbackSaveResult>;
}
