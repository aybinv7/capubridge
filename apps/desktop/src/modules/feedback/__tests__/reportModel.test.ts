import { describe, expect, test } from "vite-plus/test";
import type { FeedbackEnvironment } from "@/runtime/ipc";
import type { ConsoleEntry, ConsoleExceptionEntry } from "@/types/console.types";
import type { NetworkEntry } from "@/types/network.types";
import { reportKind } from "../reportKinds";
import { attachmentRows } from "../attachmentRows";
import { canSubmit, reportSections, type ReportForm, type ReportSnapshot } from "../reportModel";
import {
  CONSOLE_LINE_LIMIT,
  consoleSection,
  deviceFacts,
  failedRequestsSection,
} from "../reportSections";
import { reportFileName, reportSummary } from "../reportSummary";

const environment: FeedbackEnvironment = {
  appVersion: "3.3.0",
  os: "windows",
  osVersion: "Windows 11 Pro",
  arch: "x86_64",
  webviewVersion: "131.0",
  debugBuild: false,
};

function consoleEntry(seq: number, level: ConsoleEntry["level"] = "log"): ConsoleEntry {
  return {
    seq,
    id: `c${seq}`,
    targetId: "t",
    timestamp: seq,
    timestampLabel: "",
    level,
    source: "console-api",
    message: `line ${seq}`,
    args: [],
    parentId: null,
    isGroup: false,
    groupCollapsed: false,
    origin: "runtime",
    type: level,
    url: null,
    lineNumber: null,
    columnNumber: null,
  };
}

function request(overrides: Partial<NetworkEntry>): NetworkEntry {
  return {
    requestId: "r",
    url: "https://api.example.com/items",
    method: "GET",
    requestHeaders: { authorization: "Bearer x" },
    hasPostData: false,
    httpStatus: 200,
    statusText: "OK",
    responseHeaders: {},
    mimeType: "application/json",
    protocol: "h2",
    remoteAddress: "",
    startedAt: 1,
    startTimestamp: 10,
    responseTimestamp: 10.1,
    finishedTimestamp: 10.25,
    timing: null,
    transferSize: 0,
    resourceSize: 0,
    state: "finished",
    resourceType: "fetch",
    fromDiskCache: false,
    fromServiceWorker: false,
    fromPrefetchCache: false,
    initiatorType: "script",
    ...overrides,
  } as NetworkEntry;
}

function snapshot(overrides: Partial<ReportSnapshot> = {}): ReportSnapshot {
  return {
    takenAt: Date.UTC(2026, 11, 2, 14, 5),
    screen: { name: "network", path: "/network" },
    device: deviceFacts(
      {
        serial: "SERIAL123",
        model: "Pixel 7",
        product: "panther",
        transportId: "1",
        deviceKind: "physical",
        connectionType: "usb",
        status: "online",
        androidVersion: "14",
        apiLevel: 34,
      },
      {
        id: "t",
        type: "page",
        title: "Shop",
        url: "https://localhost/orders?id=42",
        source: "adb",
        packageName: "com.example.shop",
      },
    ),
    appErrors: [{ at: 1, source: "toast", message: "Could not copy" }],
    steps: [{ at: 1, kind: "screen", label: "network" }],
    console: consoleSection([consoleEntry(1, "error")], []),
    failedRequests: failedRequestsSection([request({ httpStatus: 500, statusText: "Error" })]),
    ...overrides,
  };
}

const form: ReportForm = {
  kind: "bug",
  title: "Body does not load",
  description: "Open a 4 MB upload",
  error: { title: "The app kept no copy of this body", detail: "CDPProtocolError" },
};

describe("report sections", () => {
  test("console keeps the newest lines and counts the rest", () => {
    const entries = Array.from({ length: CONSOLE_LINE_LIMIT + 5 }, (_, i) => consoleEntry(i));
    const exceptions = [
      { timestamp: 3, message: "boom", url: null, lineNumber: 1, stack: ["a", "b"] },
    ];
    const section = consoleSection(entries, exceptions as ConsoleExceptionEntry[]);
    expect(section.lines).toHaveLength(CONSOLE_LINE_LIMIT);
    expect(section.lines[0].message).toBe("line 5");
    expect(section.omittedLines).toBe(5);
    expect(section.exceptions[0].stack).toEqual(["a", "b"]);
  });

  test("failed requests keep failures and 4xx/5xx without headers", () => {
    const section = failedRequestsSection([
      request({ httpStatus: 200 }),
      request({ httpStatus: 404, statusText: "Not Found" }),
      request({
        state: "failed",
        httpStatus: null,
        errorText: "net::ERR_FAILED",
        finishedTimestamp: null,
      }),
    ]);
    expect(section.total).toBe(2);
    expect(section.requests[0]).toMatchObject({ status: 404, durationMs: 250 });
    expect(section.requests[1]).toMatchObject({ error: "net::ERR_FAILED", durationMs: null });
    expect(JSON.stringify(section)).not.toContain("Bearer");
  });

  test("device facts leave out the serial and the page address", () => {
    const facts = snapshot().device;
    expect(JSON.stringify(facts)).not.toContain("SERIAL123");
    expect(facts.target?.origin).toBe("https://localhost");
  });

  test("only attached and available sections are written", () => {
    const attachments = { ...reportKind("bug").attachments, steps: false };
    const sections = reportSections(form, environment, snapshot({ console: null }), attachments);
    expect(Object.keys(sections).sort()).toEqual([
      "app-errors",
      "device",
      "failed-requests",
      "report",
    ]);
    expect(sections.report).toMatchObject({
      kind: "bug",
      title: "Body does not load",
      environment,
    });
  });

  test("an idea carries no logs by default", () => {
    const sections = reportSections(
      { ...form, kind: "idea" },
      environment,
      snapshot(),
      reportKind("idea").attachments,
    );
    expect(Object.keys(sections).sort()).toEqual(["device", "report"]);
  });

  test("a report needs a title or a description", () => {
    expect(canSubmit({ ...form, title: " ", description: "" })).toBe(false);
    expect(canSubmit({ ...form, title: "", description: "x" })).toBe(true);
  });
});

describe("report summary", () => {
  test("reads as Markdown with the facts and what is attached", () => {
    const text = reportSummary(form, environment, snapshot(), reportKind("bug").attachments);
    expect(text.startsWith("# Problem: Body does not load\n")).toBe(true);
    expect(text).toContain("> About this error: The app kept no copy of this body");
    expect(text).toContain("| Capubridge | 3.3.0 |");
    expect(text).toContain("| Device | Pixel 7 · Android 14 · API 34 · physical |");
    expect(text).toContain("| App | com.example.shop |");
    expect(text).toContain("- Could not copy");
    expect(text).toContain(
      "Attached: device and app, Capubridge errors and log, recent steps, app console, failed requests.",
    );
  });

  test("leaves the device out when it is not attached", () => {
    const attachments = { ...reportKind("bug").attachments, device: false };
    expect(reportSummary(form, environment, snapshot(), attachments)).not.toContain("Pixel 7");
  });

  test("names the file by kind and local time", () => {
    expect(reportFileName(form, new Date(2026, 11, 2, 9, 7))).toBe(
      "capubridge-bug-20261202-0907.zip",
    );
  });
});

describe("attachment rows", () => {
  test("say what each attachment would carry", () => {
    const rows = attachmentRows(
      snapshot({ console: null, failedRequests: { total: 0, requests: [] } }),
    );
    const byKey = Object.fromEntries(rows.map((row) => [row.key, row]));
    expect(byKey.device.detail).toBe("Pixel 7 · Android 14 · com.example.shop");
    expect(byKey.console).toMatchObject({ detail: "No app connected", available: false });
    expect(byKey.failedRequests).toMatchObject({ detail: "None", available: false });
    expect(byKey.appDiagnostics.detail).toBe("1 error this session, log file");
  });
});
