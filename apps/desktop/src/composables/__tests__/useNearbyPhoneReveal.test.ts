// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, test, vi } from "vite-plus/test";
import { createApp, reactive, type App } from "vue";
import type { FileDragEvent } from "@/runtime/ipc";

const ipc = vi.hoisted(() => ({ drag: (_event: FileDragEvent) => {}, unlisten: vi.fn() }));
vi.mock("@/runtime/ipc", () => ({
  listenFileDrags: async (onEvent: typeof ipc.drag) => {
    ipc.drag = onEvent;
    return ipc.unlisten;
  },
}));

const context = reactive({ kind: "none", device: null as { status: string } | null });
const devices = reactive({ onlineDevices: [] as unknown[] });
const mirror = reactive({
  isOpen: false,
  isDetached: false,
  open: () => (mirror.isOpen = true),
  close: () => (mirror.isOpen = false),
});
const nearby = reactive({ shown: null as object | null, list: async () => {} });
const sends = reactive({ current: null as object | null, waiting: 0, held: [] as object[] });
vi.mock("@/stores/activeContext.store", () => ({ useActiveContextStore: () => context }));
vi.mock("@/stores/devices.store", () => ({ useDevicesStore: () => devices }));
vi.mock("@/stores/mirror.store", () => ({ useMirrorStore: () => mirror }));
vi.mock("@/stores/nearbyPhones.store", () => ({ useNearbyPhonesStore: () => nearby }));
vi.mock("@/stores/deviceSend.store", () => ({ useDeviceSendStore: () => sends }));

const { useNearbyPhoneReveal } = await import("../useNearbyPhoneReveal");

const AT = { x: 1, y: 1 };
const paths = ["C:\\a.txt"];
let app: App;
let reveal: ReturnType<typeof useNearbyPhoneReveal>;

beforeEach(async () => {
  vi.useFakeTimers();
  Object.assign(context, { kind: "none", device: null });
  devices.onlineDevices = [];
  Object.assign(mirror, { isOpen: false, isDetached: false });
  nearby.shown = {};
  Object.assign(sends, { current: null, waiting: 0, held: [] });
  app = createApp({
    setup() {
      reveal = useNearbyPhoneReveal();
      return () => null;
    },
  });
  app.mount(document.createElement("div"));
  await vi.advanceTimersByTimeAsync(0);
});

afterEach(() => {
  app.unmount();
  vi.useRealTimers();
});

test("the phone comes out for dragged files and leaves when they do", () => {
  ipc.drag({ type: "enter", paths, point: AT });
  expect(mirror.isOpen).toBe(true);
  ipc.drag({ type: "leave" });
  expect(mirror.isOpen).toBe(false);
});

test("it stays when it got the files, and leaves when they were let go elsewhere", () => {
  ipc.drag({ type: "enter", paths, point: AT });
  ipc.drag({ type: "drop", paths, point: AT });
  vi.runAllTimers();
  expect(mirror.isOpen).toBe(false);

  ipc.drag({ type: "enter", paths, point: AT });
  sends.held = [{}];
  ipc.drag({ type: "drop", paths, point: AT });
  vi.runAllTimers();
  expect(mirror.isOpen).toBe(true);
  ipc.drag({ type: "leave" });
  expect(mirror.isOpen).toBe(true);
});

test("a column the person opened is never closed", () => {
  mirror.isOpen = true;
  ipc.drag({ type: "enter", paths, point: AT });
  ipc.drag({ type: "leave" });
  expect(mirror.isOpen).toBe(true);
});

test("nothing opens without a phone, without files or over a page of this computer", () => {
  nearby.shown = null;
  ipc.drag({ type: "enter", paths, point: AT });
  nearby.shown = {};
  ipc.drag({ type: "enter", paths: [], point: AT });
  context.kind = "local";
  ipc.drag({ type: "enter", paths, point: AT });
  expect(mirror.isOpen).toBe(false);
});

test("the phone shows itself at the start only when none is connected", async () => {
  devices.onlineDevices = [{}];
  await reveal.showAtStart();
  expect(mirror.isOpen).toBe(false);
  devices.onlineDevices = [];
  await reveal.showAtStart();
  expect(mirror.isOpen).toBe(true);
});
