import { beforeEach, expect, test, vi } from "vite-plus/test";
import { createPinia, setActivePinia } from "pinia";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import type { NearbyShareStatus } from "@/types/nearbyShare.types";

const ipc = vi.hoisted(() => ({ invoke: vi.fn(), toastError: vi.fn() }));
vi.mock("@/runtime/ipc", () => ({
  invokeCommand: ipc.invoke,
  listenEvent: async () => () => {},
}));
vi.mock("@/lib/toast", () => ({ toast: { error: ipc.toastError, warning: vi.fn() } }));

const { useNearbyPhonesStore } = await import("../nearbyPhones.store");
const { useDeviceSendStore } = await import("../deviceSend.store");
const { useNearbyShareStore } = await import("../nearbyShare.store");

const REPORT = {
  stopped: false,
  sentCount: 1,
  fileCount: 1,
  totalBytes: 1,
  names: ["a.txt"],
  unreadable: [],
  shownOnPhone: false,
};

let phones: NearbyPhone[];
let answer: () => unknown;

function phone(fingerprint: string, reachable: boolean): NearbyPhone {
  return { fingerprint, name: fingerprint, model: null, lastSeen: 1, reachable };
}

function sentCommands(): string[] {
  return ipc.invoke.mock.calls.map(([name]) => name).filter((name) => name.includes("_send_"));
}

function trusting(...fingerprints: string[]): NearbyShareStatus {
  return {
    enabled: true,
    listening: true,
    name: "Desk",
    folder: "C:\\Downloads",
    usualPort: true,
    problem: null,
    trusted: fingerprints.map((fingerprint) => ({ fingerprint, name: fingerprint, trustedAt: 1 })),
  };
}

beforeEach(() => {
  setActivePinia(createPinia());
  ipc.toastError.mockReset();
  answer = () => REPORT;
  ipc.invoke.mockReset();
  ipc.invoke.mockImplementation(async (name: string) =>
    name === "nearby_phones" ? phones : answer(),
  );
});

test("files for a sleeping phone wait and go over once when it answers", async () => {
  const nearby = useNearbyPhonesStore();
  const sends = useDeviceSendStore();
  answer = () => {
    throw new Error("phone-asleep");
  };
  await sends.send({ kind: "nearby", fingerprint: "A" }, ["C:\\a.txt"]);
  await sends.sendText("A", "hello");
  expect(sends.held).toHaveLength(2);
  expect(sends.current).toBeNull();
  expect(ipc.toastError).not.toHaveBeenCalled();

  phones = [phone("A", false), phone("B", true)];
  await nearby.look();
  expect(sentCommands()).toHaveLength(2);

  answer = () => REPORT;
  phones = [phone("A", true)];
  await nearby.look();
  await vi.waitFor(() => expect(sentCommands()).toHaveLength(4));
  expect(sends.held).toHaveLength(0);
  await nearby.look();
  expect(sentCommands()).toHaveLength(4);
});

test("a phone that refuses or a dead cable is reported and does not wait", async () => {
  const sends = useDeviceSendStore();
  answer = () => {
    throw new Error("phone-full");
  };
  await sends.send({ kind: "nearby", fingerprint: "A" }, ["C:\\a.txt"]);
  expect(ipc.toastError).toHaveBeenCalledWith("a.txt did not reach the phone", {
    description: "The phone has no space left",
  });
  expect(sends.held).toHaveLength(0);
});

test("what waits can be forgotten, for that phone only", async () => {
  const sends = useDeviceSendStore();
  answer = () => {
    throw new Error("phone-busy");
  };
  await sends.send({ kind: "nearby", fingerprint: "A" }, ["C:\\a.txt"]);
  await sends.send({ kind: "nearby", fingerprint: "B" }, ["C:\\b.txt"]);
  sends.discardHeld({ kind: "nearby", fingerprint: "A" });
  expect(sends.held.map((job) => job.destination)).toEqual([{ kind: "nearby", fingerprint: "B" }]);
});

test("shows a phone that answers first and then stays with it", async () => {
  const nearby = useNearbyPhonesStore();
  phones = [phone("A", false), phone("B", true)];
  await nearby.look();
  expect(nearby.shown?.fingerprint).toBe("B");
  phones = [phone("A", true), phone("B", false)];
  await nearby.look();
  expect(nearby.shown?.fingerprint).toBe("B");
  nearby.show("A");
  phones = [phone("B", true)];
  await nearby.look();
  expect(nearby.shown?.fingerprint).toBe("B");
  expect(nearby.pinned).toBe(false);
});

test("a phone that only shared here is shown too, and what was dropped goes once it allows", async () => {
  const nearby = useNearbyPhonesStore();
  const sends = useDeviceSendStore();
  phones = [];
  answer = () => trusting("A");
  await nearby.list();
  expect(nearby.shown).toMatchObject({ fingerprint: "A", needsAllow: true });

  sends.hold({ kind: "nearby", fingerprint: "A" }, ["C:\\a.txt"]);
  await nearby.look();
  expect(sentCommands()).toHaveLength(0);

  answer = () => REPORT;
  phones = [phone("A", true)];
  await nearby.look();
  await vi.waitFor(() => expect(sentCommands()).toEqual(["nearby_phone_send_files"]));
  expect(nearby.phones).toHaveLength(1);
  expect(nearby.shown?.needsAllow).toBeUndefined();
  expect(sends.held).toHaveLength(0);
});

test("prefers a phone that takes files, and shows none while sharing is off", async () => {
  const nearby = useNearbyPhonesStore();
  phones = [phone("B", false)];
  answer = () => trusting("A");
  await nearby.list();
  expect(nearby.shown?.fingerprint).toBe("B");
  expect(nearby.phones.map((known) => known.fingerprint)).toEqual(["B", "A"]);

  phones = [];
  answer = () => ({ ...trusting("A"), enabled: false });
  await nearby.list();
  expect(useNearbyShareStore().enabled).toBe(false);
  expect(nearby.phones).toHaveLength(0);
  expect(nearby.shown).toBeNull();
});
