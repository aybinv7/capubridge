import type { ReportKind } from "@/lib/diagnostics/reportRequests";

export type AttachmentKey = "device" | "appDiagnostics" | "steps" | "console" | "failedRequests";

export interface ReportKindDefinition {
  value: ReportKind;
  label: string;
  heading: string;
  titlePlaceholder: string;
  descriptionPlaceholder: string;
  /** Attachments turned on when this kind is picked; the person can change each one. */
  attachments: Readonly<Record<AttachmentKey, boolean>>;
}

export const REPORT_KINDS: readonly ReportKindDefinition[] = [
  {
    value: "bug",
    label: "Problem",
    heading: "Report a problem",
    titlePlaceholder: "Request body does not load in Network",
    descriptionPlaceholder:
      "What did you do, what did you expect, and what happened instead? Steps to repeat it help most.",
    attachments: {
      device: true,
      appDiagnostics: true,
      steps: true,
      console: true,
      failedRequests: true,
    },
  },
  {
    value: "idea",
    label: "Idea",
    heading: "Suggest a feature",
    titlePlaceholder: "Export the console as a file",
    descriptionPlaceholder: "What are you trying to do, and what gets in the way today?",
    attachments: {
      device: true,
      appDiagnostics: false,
      steps: false,
      console: false,
      failedRequests: false,
    },
  },
  {
    value: "question",
    label: "Question",
    heading: "Ask a question",
    titlePlaceholder: "How do I read an app's SQLite database?",
    descriptionPlaceholder: "What are you trying to do, and what have you tried?",
    attachments: {
      device: true,
      appDiagnostics: false,
      steps: true,
      console: false,
      failedRequests: false,
    },
  },
];

export function reportKind(value: ReportKind): ReportKindDefinition {
  return REPORT_KINDS.find((kind) => kind.value === value) ?? REPORT_KINDS[0];
}
