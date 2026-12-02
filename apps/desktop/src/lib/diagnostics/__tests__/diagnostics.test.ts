import { afterEach, describe, expect, test, vi } from "vite-plus/test";
import { appErrorCount, appErrorSnapshot, clearAppErrors, recordAppError } from "../appErrors";
import { breadcrumbSnapshot, recordBreadcrumb } from "../breadcrumbs";
import { errorText, plainText } from "../errorText";
import { canReport, listenForReports, requestReport } from "../reportRequests";

afterEach(() => clearAppErrors());

describe("app errors", () => {
  test("keep the newest fifty", () => {
    for (let i = 0; i < 55; i += 1) recordAppError("toast", `error ${i}`);
    const kept = appErrorSnapshot();
    expect(kept).toHaveLength(50);
    expect(kept[0].message).toBe("error 5");
    expect(appErrorCount.value).toBe(50);
  });

  test("describe thrown values", () => {
    const error = new TypeError("bad");
    expect(errorText(error).message).toBe("TypeError: bad");
    expect(errorText({ code: 1 }).message).toBe('{"code":1}');
    expect(errorText("x".repeat(3000)).message).toHaveLength(2001);
    expect(plainText(42)).toBe("42");
    expect(plainText({})).toBeNull();
  });
});

describe("breadcrumbs", () => {
  test("skip a repeat of the last step", () => {
    const before = breadcrumbSnapshot().length;
    recordBreadcrumb("screen", "network-repeat");
    recordBreadcrumb("screen", "network-repeat");
    expect(breadcrumbSnapshot()).toHaveLength(before + 1);
  });
});

describe("report requests", () => {
  test("reach the one listener until it stops", () => {
    const listener = vi.fn();
    const stop = listenForReports(listener);
    expect(canReport()).toBe(true);
    requestReport({ kind: "idea" });
    expect(listener).toHaveBeenCalledWith({ kind: "idea" });
    stop();
    expect(canReport()).toBe(false);
    requestReport({ kind: "bug" });
    expect(listener).toHaveBeenCalledTimes(1);
  });
});
