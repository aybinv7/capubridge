import type { ADBDevice } from "@/types/adb.types";
import type { CDPTarget } from "@/types/cdp.types";
import type { ConsoleEntry, ConsoleExceptionEntry } from "@/types/console.types";
import type { NetworkEntry } from "@/types/network.types";

export const CONSOLE_LINE_LIMIT = 200;
export const EXCEPTION_LIMIT = 20;
export const FAILED_REQUEST_LIMIT = 50;
const MAX_TEXT = 2_000;
const MAX_STACK_LINES = 8;

export interface ConsoleLine {
  at: number;
  level: string;
  message: string;
  source: string;
  url: string | null;
  line: number | null;
}

export interface ConsoleException {
  at: number;
  message: string;
  url: string | null;
  line: number | null;
  stack: string[];
}

export interface ConsoleSection {
  lines: ConsoleLine[];
  exceptions: ConsoleException[];
  /** Lines the console held that the report leaves out, oldest first. */
  omittedLines: number;
}

export interface FailedRequest {
  at: number;
  method: string;
  url: string;
  status: number | null;
  statusText: string;
  error: string | null;
  type: string;
  durationMs: number | null;
}

export interface FailedRequestsSection {
  requests: FailedRequest[];
  total: number;
}

export interface DeviceFacts {
  device: {
    model: string;
    androidVersion: string | null;
    apiLevel: number | null;
    kind: ADBDevice["deviceKind"];
    connection: ADBDevice["connectionType"];
    status: ADBDevice["status"];
  } | null;
  target: {
    type: CDPTarget["type"];
    source: CDPTarget["source"];
    packageName: string | null;
    origin: string | null;
  } | null;
}

function clip(text: string): string {
  return text.length > MAX_TEXT ? `${text.slice(0, MAX_TEXT)}…` : text;
}

function originOf(url: string): string | null {
  try {
    const parsed = new URL(url);
    return parsed.origin === "null" ? `${parsed.protocol}//` : parsed.origin;
  } catch {
    return null;
  }
}

/** The newest console lines and exceptions of the inspected app, cut to report size. */
export function consoleSection(
  entries: readonly ConsoleEntry[],
  exceptions: readonly ConsoleExceptionEntry[],
): ConsoleSection {
  const kept = entries.slice(-CONSOLE_LINE_LIMIT);
  return {
    lines: kept.map((entry) => ({
      at: entry.timestamp,
      level: entry.level,
      message: clip(entry.message),
      source: entry.source,
      url: entry.url,
      line: entry.lineNumber,
    })),
    exceptions: exceptions.slice(-EXCEPTION_LIMIT).map((exception) => ({
      at: exception.timestamp,
      message: clip(exception.message),
      url: exception.url,
      line: exception.lineNumber,
      stack: exception.stack.slice(0, MAX_STACK_LINES),
    })),
    omittedLines: entries.length - kept.length,
  };
}

export function isFailedRequest(entry: NetworkEntry): boolean {
  return entry.state === "failed" || (entry.httpStatus ?? 0) >= 400;
}

/** Requests that failed or answered 4xx/5xx, newest last, without headers or bodies. */
export function failedRequestsSection(entries: readonly NetworkEntry[]): FailedRequestsSection {
  const failed = entries.filter(isFailedRequest);
  return {
    total: failed.length,
    requests: failed.slice(-FAILED_REQUEST_LIMIT).map((entry) => ({
      at: entry.startedAt,
      method: entry.method,
      url: clip(entry.url),
      status: entry.httpStatus,
      statusText: entry.statusText,
      error: entry.errorText ?? null,
      type: entry.resourceType,
      durationMs:
        entry.finishedTimestamp === null
          ? null
          : Math.round((entry.finishedTimestamp - entry.startTimestamp) * 1000),
    })),
  };
}

/** The device and app being inspected, without the serial or the page address. */
export function deviceFacts(device: ADBDevice | null, target: CDPTarget | null): DeviceFacts {
  return {
    device: device
      ? {
          model: device.model,
          androidVersion: device.androidVersion ?? null,
          apiLevel: device.apiLevel ?? null,
          kind: device.deviceKind,
          connection: device.connectionType,
          status: device.status,
        }
      : null,
    target: target
      ? {
          type: target.type,
          source: target.source,
          packageName: target.packageName ?? null,
          origin: originOf(target.url),
        }
      : null,
  };
}
