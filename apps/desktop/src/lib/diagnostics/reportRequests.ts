export type ReportKind = "bug" | "idea" | "question";

/** An error a report starts from, e.g. the toast whose "Report" button was pressed. */
export interface ReportedError {
  title: string;
  detail?: string;
}

export interface ReportRequest {
  kind: ReportKind;
  error?: ReportedError;
}

type ReportListener = (request: ReportRequest) => void;

let listener: ReportListener | null = null;

/**
 * Lets the report dialog answer requests from anywhere (toasts, error panels) without those
 * places depending on it. One dialog listens at a time; the returned function stops it.
 */
export function listenForReports(next: ReportListener): () => void {
  listener = next;
  return () => {
    if (listener === next) listener = null;
  };
}

export function canReport(): boolean {
  return listener !== null;
}

export function requestReport(request: ReportRequest) {
  listener?.(request);
}
