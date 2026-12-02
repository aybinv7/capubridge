import { describe, expect, test } from "vite-plus/test";
import { reportReference, sentDescription } from "../uploadOutcome";

const sessionId = "0b7e3c1a-1f2d-4c3b-9a8e-123456789abc";

describe("a sent report", () => {
  test("is referenced by the first block of its session id", () => {
    expect(reportReference(sessionId)).toBe("0b7e3c1a");
  });

  test("says where it went, its size and its reference", () => {
    expect(
      sentDescription({ sessionId, host: "reports.example.com", bytes: 2048, dropped: [] }),
    ).toBe("Sent to reports.example.com, 2 KB. Reference 0b7e3c1a.");
  });

  test("names what was left out to fit", () => {
    expect(
      sentDescription({
        sessionId,
        host: null,
        bytes: 10,
        dropped: ["capubridge-log", "capubridge-target-console"],
      }),
    ).toBe("Sent, 10 B. Reference 0b7e3c1a. Left out to fit: the log file, the app console.");
  });
});
