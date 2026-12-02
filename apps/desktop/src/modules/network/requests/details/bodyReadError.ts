import { MAX_KEPT_BODIES_BYTES, MAX_KEPT_BODY_BYTES } from "@/lib/network-capture-buffers";
import { formatBytes } from "@/shared/format/numbers";

export interface BodyReadProblem {
  title: string;
  text?: string;
  detail: string;
  /** False when asking again cannot succeed, because the WebView no longer holds the body. */
  retryable: boolean;
}

const NOT_KEPT = [
  "no post data available",
  "no data found for resource",
  "no resource with given",
] as const;

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Whether the WebView answered that it holds no copy of the body, so a retry cannot help. */
export function isBodyNotKept(error: unknown): boolean {
  const message = messageOf(error).toLowerCase();
  return NOT_KEPT.some((fragment) => message.includes(fragment));
}

/** What to tell the user when the app's WebView cannot hand over a request or response body. */
export function describeBodyReadError(
  error: unknown,
  part: "request" | "response",
): BodyReadProblem {
  const detail = `${error instanceof Error ? error.name : "Error"}: ${messageOf(error)}`;
  const noun = part === "request" ? "body" : "response";
  if (!isBodyNotKept(error)) {
    return {
      title: `The app did not hand over this ${noun}`,
      text: part === "response" ? "Reload the page to capture it again." : undefined,
      detail,
      retryable: true,
    };
  }
  return {
    title: `The app kept no copy of this ${noun}`,
    text:
      `The WebView keeps a body only up to ${formatBytes(MAX_KEPT_BODY_BYTES)}, ` +
      `and drops the oldest once ${formatBytes(MAX_KEPT_BODIES_BYTES)} of bodies are held. ` +
      "Send the request again to read it.",
    detail,
    retryable: false,
  };
}
