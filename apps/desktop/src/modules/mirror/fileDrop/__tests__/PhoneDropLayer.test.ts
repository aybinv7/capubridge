// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, test, vi } from "vite-plus/test";
import { createPinia } from "pinia";
import { createApp, defineComponent, h, nextTick, ref, type App } from "vue";
import type { FileDragEvent } from "@/runtime/ipc";
import type { DeviceSendProgressEvent, DeviceSendReport } from "@/types/deviceSend.types";

const ipc = vi.hoisted(() => ({
  invoke: vi.fn(),
  drag: (_event: FileDragEvent) => {},
  progress: (_event: DeviceSendProgressEvent) => {},
  unlisten: vi.fn(),
  toastError: vi.fn(),
}));

vi.mock("@/runtime/ipc", () => ({
  invokeCommand: ipc.invoke,
  listenEvent: async (_name: string, onEvent: typeof ipc.progress) => {
    ipc.progress = onEvent;
    return () => {};
  },
  listenFileDrags: async (onEvent: typeof ipc.drag) => {
    ipc.drag = onEvent;
    return ipc.unlisten;
  },
}));
vi.mock("@/lib/toast", () => ({ toast: { error: ipc.toastError, warning: vi.fn() } }));
vi.mock("@/shared/components/presentation/IconAction.vue", () => ({
  default: defineComponent({
    props: { label: { type: String, required: true } },
    render() {
      return h("button", { "aria-label": this.label });
    },
  }),
}));

const { default: PhoneDropLayer } = await import("../PhoneDropLayer.vue");

const ON_PHONE = { x: 150, y: 300 };
const BESIDE_PHONE = { x: 900, y: 300 };
const REPORT: DeviceSendReport = {
  stopped: false,
  sentCount: 1,
  fileCount: 1,
  totalBytes: 200,
  names: ["trip.jpg"],
  unreadable: [],
  shownOnPhone: true,
};

let app: App | null = null;
let root: HTMLElement;
const serial = ref<string | null>("phone-1");
const readiness = ref<"ready" | "needsAllow">("ready");

async function settle() {
  for (let turn = 0; turn < 6; turn += 1) await Promise.resolve();
  await nextTick();
}

function text() {
  return root.querySelector('[role="status"]')?.textContent?.replace(/\s+/g, " ").trim() ?? "";
}

beforeEach(async () => {
  ipc.invoke.mockReset();
  ipc.toastError.mockReset();
  serial.value = "phone-1";
  readiness.value = "ready";
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(
    new DOMRect(0, 0, 300, 600),
  );
  HTMLElement.prototype.animate = vi.fn(() => ({ onfinish: null }) as unknown as Animation);
  root = document.createElement("div");
  document.body.append(root);
  app = createApp({
    render: () =>
      h(PhoneDropLayer, {
        destination: serial.value ? { kind: "adb", serial: serial.value } : null,
        radius: 30,
        readiness: readiness.value,
      }),
  });
  app.use(createPinia());
  app.mount(root);
  await settle();
});

afterEach(() => {
  app?.unmount();
  root.remove();
  vi.restoreAllMocks();
});

test("invites over the phone and sends what is let go there", async () => {
  let finish: (report: DeviceSendReport) => void = () => {};
  ipc.invoke.mockReturnValue(new Promise((resolve) => (finish = resolve)));
  const paths = ["C:\\Pictures\\trip.jpg"];

  ipc.drag({ type: "enter", paths, point: BESIDE_PHONE });
  await settle();
  expect(root.querySelector("[data-drop]")?.getAttribute("data-drop")).toBe("window");
  ipc.drag({ type: "over", point: ON_PHONE });
  await settle();
  expect(text()).toBe("Let go to send to Downloads");

  ipc.drag({ type: "drop", paths, point: ON_PHONE });
  await settle();
  const [command, args] = ipc.invoke.mock.calls[0] ?? [];
  expect(command).toBe("device_send_files");
  expect(args).toMatchObject({ serial: "phone-1", paths });
  expect(text()).toBe("Sending trip.jpg");

  ipc.progress({ id: args.id, sentBytes: 100, totalBytes: 200 });
  ipc.progress({ id: "another", sentBytes: 200, totalBytes: 200 });
  await settle();
  expect(root.querySelector('[role="progressbar"]')?.getAttribute("aria-valuenow")).toBe("50");

  finish(REPORT);
  await settle();
  expect(text()).toBe("trip.jpg is in Downloads");
});

test("ignores files let go beside the phone and drags without files", async () => {
  ipc.drag({ type: "enter", paths: ["C:\\a.txt"], point: ON_PHONE });
  ipc.drag({ type: "drop", paths: ["C:\\a.txt"], point: BESIDE_PHONE });
  ipc.drag({ type: "enter", paths: [], point: ON_PHONE });
  ipc.drag({ type: "drop", paths: [], point: ON_PHONE });
  await settle();
  expect(ipc.invoke).not.toHaveBeenCalled();
  expect(text()).toBe("");
});

test("says so when no phone is connected instead of doing nothing", async () => {
  serial.value = null;
  await settle();
  ipc.drag({ type: "enter", paths: ["C:\\a.txt"], point: ON_PHONE });
  await settle();
  expect(text()).toBe("Connect the phone to send files");
  ipc.drag({ type: "drop", paths: ["C:\\a.txt"], point: ON_PHONE });
  await settle();
  expect(ipc.invoke).not.toHaveBeenCalled();
});

test("a failed send explains itself and the next drop still goes", async () => {
  ipc.invoke.mockRejectedValueOnce(new Error("Device not found: could not find device x"));
  ipc.invoke.mockResolvedValueOnce(REPORT);
  ipc.drag({ type: "enter", paths: ["C:\\a.txt"], point: ON_PHONE });
  ipc.drag({ type: "drop", paths: ["C:\\a.txt"], point: ON_PHONE });
  ipc.drag({ type: "enter", paths: ["C:\\trip.jpg"], point: ON_PHONE });
  ipc.drag({ type: "drop", paths: ["C:\\trip.jpg"], point: ON_PHONE });
  await settle();
  await settle();
  expect(ipc.toastError).toHaveBeenCalledWith("a.txt did not reach the phone", {
    description: "The phone is no longer connected",
  });
  expect(ipc.invoke).toHaveBeenCalledTimes(2);
  expect(text()).toBe("trip.jpg is in Downloads");
});

test("keeps files for a phone that has not allowed this computer yet", async () => {
  readiness.value = "needsAllow";
  await settle();
  ipc.drag({ type: "enter", paths: ["C:\\trip.jpg"], point: ON_PHONE });
  await settle();
  expect(text()).toBe("Let go, it waits for your Allow");
  ipc.drag({ type: "drop", paths: ["C:\\trip.jpg"], point: ON_PHONE });
  await settle();
  expect(ipc.invoke).not.toHaveBeenCalled();
  expect(text()).toBe("trip.jpg is waiting");
});

test("a phone that comes on screen during the drag still takes the drop", async () => {
  ipc.invoke.mockResolvedValue(REPORT);
  ipc.drag({ type: "over", point: ON_PHONE });
  await settle();
  expect(text()).toBe("Let go to send to Downloads");
  ipc.drag({ type: "drop", paths: ["C:\\trip.jpg"], point: ON_PHONE });
  await settle();
  expect(ipc.invoke).toHaveBeenCalledTimes(1);
});
