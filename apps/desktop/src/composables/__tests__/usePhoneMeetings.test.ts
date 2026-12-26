import { beforeEach, expect, test, vi } from "vite-plus/test";
import { effectScope, nextTick, reactive, type EffectScope } from "vue";

const ipc = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@/runtime/ipc", () => ({ invokeCommand: ipc.invoke }));

interface Device {
  serial: string;
  isStale?: boolean;
  deviceKind?: string;
}

const devices = reactive({ onlineDevices: [] as Device[] });
const share = reactive({ status: null as { listening: boolean } | null });
const sends = reactive({ current: null as object | null });
vi.mock("@/stores/devices.store", () => ({ useDevicesStore: () => devices }));
vi.mock("@/stores/nearbyShare.store", () => ({ useNearbyShareStore: () => share }));
vi.mock("@/stores/deviceSend.store", () => ({ useDeviceSendStore: () => sends }));

const { usePhoneMeetings } = await import("../usePhoneMeetings");

let scope: EffectScope;
const asked = () => ipc.invoke.mock.calls.map(([, { serial }]) => serial);

async function settle() {
  await nextTick();
  await Promise.resolve();
}

beforeEach(() => {
  scope?.stop();
  ipc.invoke.mockReset();
  ipc.invoke.mockResolvedValue(true);
  devices.onlineDevices = [
    { serial: "r4ge" },
    { serial: "old", isStale: true },
    { serial: "emulator-5554", deviceKind: "emulator" },
  ];
  share.status = { listening: true };
  sends.current = null;
  scope = effectScope();
});

test("meets each connected phone once per connection, and only while sharing is on", async () => {
  share.status = { listening: false };
  scope.run(usePhoneMeetings);
  expect(asked()).toEqual([]);
  share.status = { listening: true };
  await settle();
  devices.onlineDevices = [{ serial: "r4ge" }, { serial: "b" }];
  await settle();
  expect(asked()).toEqual(["r4ge", "b"]);
  devices.onlineDevices = [{ serial: "b" }];
  await settle();
  devices.onlineDevices = [{ serial: "r4ge" }, { serial: "b" }];
  await settle();
  expect(asked()).toEqual(["r4ge", "b", "r4ge"]);
});

test("asks again when files showed that the phone has a helper now", async () => {
  const sent = () => ({
    phase: "finished",
    job: { destination: { kind: "adb", serial: "r4ge" } },
    report: { shownOnPhone: true },
  });
  ipc.invoke.mockResolvedValueOnce(false);
  scope.run(usePhoneMeetings);
  await settle();
  sends.current = sent();
  await settle();
  expect(asked()).toEqual(["r4ge", "r4ge"]);
  sends.current = sent();
  await settle();
  expect(asked()).toEqual(["r4ge", "r4ge"]);
});
