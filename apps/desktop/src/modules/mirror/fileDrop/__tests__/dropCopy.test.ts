import { describe, expect, test } from "vite-plus/test";
import type { DeviceSend } from "@/stores/deviceSend.store";
import type { DeviceSendReport } from "@/types/deviceSend.types";
import type { SendJob } from "@/stores/deviceSend.jobs";
import { describeHeld, describeSend } from "../dropCopy";

function said(send: DeviceSend, waiting = 0): string {
  const { before, name, after } = describeSend(send, waiting);
  return [before, name, after].filter(Boolean).join(" ");
}

function files(...paths: string[]): SendJob {
  return { id: "1", kind: "files", destination: { kind: "nearby", fingerprint: "A" }, paths };
}

const TEXT: SendJob = {
  id: "2",
  kind: "text",
  destination: { kind: "nearby", fingerprint: "A" },
  text: "hello",
};

function sending(paths: string[], stopping = false): DeviceSend {
  return { job: files(...paths), phase: "sending", sentBytes: 0, totalBytes: 9, stopping };
}

function finished(report: Partial<DeviceSendReport>): DeviceSend {
  return {
    job: files("trip.jpg"),
    phase: "finished",
    report: {
      stopped: false,
      sentCount: 1,
      fileCount: 1,
      totalBytes: 9,
      names: ["trip.jpg"],
      unreadable: [],
      shownOnPhone: false,
      ...report,
    },
  };
}

describe("describeSend", () => {
  test("names one file, counts several, and mentions what waits", () => {
    expect(said(sending(["trip.jpg"]))).toBe("Sending trip.jpg");
    expect(said(sending(["trip.jpg"]), 2)).toBe("Sending trip.jpg and 2 more");
    expect(said(sending(["a", "b", "c"]))).toBe("Sending 3 items");
    expect(said(sending(["a"], true))).toBe("Stopping");
  });

  test("a text is ready to paste, and nobody reads it aloud", () => {
    const text = { phase: "sending", sentBytes: 0, totalBytes: 0, stopping: false } as const;
    expect(said({ job: TEXT, ...text })).toBe("Sending what you copied");
    expect(said({ job: TEXT, phase: "finished", report: null })).toBe(
      "Copied on the phone, ready to paste",
    );
  });

  test("says what waits for the phone", () => {
    expect(describeHeld([])).toBeNull();
    expect(describeHeld([files("C:\\trip.jpg")])).toMatchObject({
      name: "trip.jpg",
      after: "is waiting",
    });
    expect(describeHeld([TEXT])?.before).toBe("What you copied is waiting");
    expect(describeHeld([files("a", "b"), TEXT])?.before).toBe("3 items are waiting");
  });

  test("uses the name the phone gave when the wanted one was taken", () => {
    expect(said(finished({ names: ["trip (2).jpg"] }))).toBe("trip (2).jpg is in Downloads");
  });

  test("never claims more than what arrived", () => {
    expect(said(finished({ sentCount: 3, fileCount: 4 }))).toBe("3 of 4 files are in Downloads");
    expect(said(finished({ sentCount: 0 }))).toBe("Nothing was sent");
    expect(said(finished({ stopped: true, sentCount: 0 }))).toBe("Stopped, nothing was sent");
    expect(said(finished({ stopped: true, sentCount: 2, fileCount: 9 }))).toBe(
      "Stopped, 2 of 9 sent",
    );
  });
});
