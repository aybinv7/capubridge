import { describe, expect, test } from "vite-plus/test";
import { CDPProtocolError } from "@capubridge/cdp-protocol";
import { describeBodyReadError, isBodyNotKept } from "../requests/details/bodyReadError";
import { NETWORK_CAPTURE_BUFFERS } from "@/lib/network-capture-buffers";

describe("body read errors", () => {
  test("a request body the WebView did not keep cannot be retried", () => {
    const error = new CDPProtocolError("No post data available for the request", -32000);
    const problem = describeBodyReadError(error, "request");
    expect(isBodyNotKept(error)).toBe(true);
    expect(problem.retryable).toBe(false);
    expect(problem.title).toBe("The app kept no copy of this body");
    expect(problem.text).toContain("20 MB");
    expect(problem.text).toContain("100 MB");
    expect(problem.detail).toBe("CDPProtocolError: No post data available for the request");
  });

  test("a response the WebView dropped cannot be retried", () => {
    for (const message of [
      "No data found for resource with given identifier",
      "No resource with given identifier found",
    ]) {
      const problem = describeBodyReadError(new CDPProtocolError(message, -32000), "response");
      expect(problem.retryable).toBe(false);
      expect(problem.title).toBe("The app kept no copy of this response");
    }
  });

  test("a closed connection stays retryable", () => {
    const problem = describeBodyReadError(
      new Error("The connection to the app's DevTools is closed"),
      "response",
    );
    expect(problem.retryable).toBe(true);
    expect(problem.title).toBe("The app did not hand over this response");
  });

  test("buffers keep bodies larger than Android's 5 MB default", () => {
    expect(NETWORK_CAPTURE_BUFFERS.maxResourceBufferSize).toBeGreaterThan(5 * 1000 * 1000);
    expect(NETWORK_CAPTURE_BUFFERS.maxTotalBufferSize).toBeGreaterThanOrEqual(
      (NETWORK_CAPTURE_BUFFERS.maxResourceBufferSize ?? 0) * 4,
    );
  });
});
