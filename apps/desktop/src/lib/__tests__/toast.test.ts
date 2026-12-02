import type { VNode } from "vue";
import { beforeEach, describe, expect, test } from "vite-plus/test";
import { dismiss, forgetToast, toast, toastEntries } from "@/lib/toast";
import { appErrorSnapshot, clearAppErrors } from "@/lib/diagnostics/appErrors";
import { listenForReports } from "@/lib/diagnostics/reportRequests";

describe("the app's toasts", () => {
  beforeEach(() => {
    toastEntries.value = [];
  });

  test("each kind gets its colour and a timeout; loading stays until replaced", () => {
    toast.success("Saved");
    toast.error("Failed", { description: "The device refused" });
    toast.loading("Copying");
    const [saved, failed, loading] = toastEntries.value;
    expect(saved).toMatchObject({ title: "Saved", color: "green", open: true });
    expect(failed).toMatchObject({ color: "red", text: "The device refused" });
    expect(failed?.timeout).toBeGreaterThan(saved?.timeout ?? 0);
    expect(loading?.timeout).toBe(0);
  });

  test("the same id replaces a toast instead of stacking a second one", () => {
    const id = toast.loading("Exporting");
    toast.success("Exported", { id });
    const open = toastEntries.value.filter((entry) => entry.open);
    expect(open).toHaveLength(1);
    expect(open[0]).toMatchObject({ id, title: "Exported", color: "green" });
  });

  test("dismiss closes, and a finished close removes the entry", () => {
    const id = toast.info("Hello");
    dismiss(id);
    expect(toastEntries.value[0]?.open).toBe(false);
    forgetToast(toastEntries.value[0]?.key ?? "");
    expect(toastEntries.value).toHaveLength(0);
  });

  test("a promise turns its loading toast into the outcome", async () => {
    const id = toast.promise(Promise.resolve(3), {
      loading: "Reading",
      success: (value) => `Read ${value}`,
      error: "Failed",
    });
    await Promise.resolve();
    await Promise.resolve();
    const open = toastEntries.value.filter((entry) => entry.open && entry.id === id);
    expect(open[0]?.title).toBe("Read 3");
  });
});

describe("error toasts and problem reports", () => {
  beforeEach(() => {
    toastEntries.value = [];
    clearAppErrors();
  });

  test("an error toast is kept for reports", () => {
    toast.error("Could not copy", { description: "Denied" });
    expect(appErrorSnapshot().at(-1)).toMatchObject({
      source: "toast",
      message: "Could not copy",
      detail: "Denied",
    });
  });

  test("offers Report with the error attached while the dialog listens", () => {
    const requests: unknown[] = [];
    const stop = listenForReports((request) => requests.push(request));
    toast.error("Could not copy", { description: "Denied" });
    const body = toastEntries.value[0]?.text as VNode;
    const buttons = (body.children as VNode[])[1].children as Array<VNode | null>;
    const report = buttons[1];
    (report!.props as { onClick: (event: unknown) => void }).onClick({}); // the Report button exists: a listener was registered
    stop();
    expect(requests).toEqual([
      { kind: "bug", error: { title: "Could not copy", detail: "Denied" } },
    ]);
  });

  test("keeps a toast's own second button", () => {
    const stop = listenForReports(() => {});
    toast.error("Failed", { cancel: { label: "Undo", onClick: () => {} } });
    stop();
    const body = toastEntries.value[0]?.text as VNode;
    const buttons = (body.children as VNode[])[1].children as Array<VNode | null>;
    expect((buttons[1]!.children as { default: () => string }).default()).toBe("Undo"); // the toast passed its own cancel button
  });
});
