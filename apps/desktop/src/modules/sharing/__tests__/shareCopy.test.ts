import { describe, expect, test } from "vite-plus/test";
import type { ADBDevice } from "@/types/adb.types";
import type { OfferedFile, ShareSender } from "@/types/nearbyShare.types";
import { flightFrames } from "../handOff";
import { isSenderOnScreen } from "../senderOnScreen";
import type { ArrivedCard, AskingCard } from "../shareCards";
import { shareDetail, sharedLink, shareTitle } from "../shareCopy";

const sender: ShareSender = { name: "Pixel", model: "Pixel 9", recognisable: true, trusted: false };

function asking(files: OfferedFile[], text: string | null = null): AskingCard {
  const totalBytes = files.reduce((sum, file) => sum + file.size, 0);
  return { phase: "asking", id: "a", sender, text, files, fileCount: files.length, totalBytes };
}

function received(card: AskingCard, more: Partial<ArrivedCard> = {}): ArrivedCard {
  const arrived = card.files.map((file) => ({ ...file, path: file.name, thumbnail: null }));
  return {
    ...card,
    phase: "arrived",
    arrived,
    failedCount: 0,
    copied: null,
    copyError: null,
    ...more,
  };
}

const picture: OfferedFile = { name: "a.jpg", size: 2048, kind: "picture" };
const video: OfferedFile = { name: "b.mp4", size: 1024, kind: "video" };

describe("shareTitle", () => {
  test("names what is shared", () => {
    expect(shareTitle(asking([picture]))).toBe("Pixel wants to share a picture");
    expect(shareTitle(asking([picture, picture]))).toBe("Pixel wants to share 2 pictures");
    expect(shareTitle(asking([picture, video]))).toBe("Pixel wants to share 2 files");
    expect(shareTitle(asking([], "hello"))).toBe("Pixel wants to share a text");
    expect(shareTitle(asking([], "https://example.com"))).toBe("Pixel wants to share a link");
  });

  test("says copied only when it was", () => {
    expect(shareTitle(received(asking([picture]), { copied: "picture" }))).toBe("Picture copied");
    expect(shareTitle(received(asking([picture])))).toBe("Picture received");
    expect(shareTitle(received(asking([], "hi"), { copied: "text" }))).toBe("Text copied");
    expect(shareTitle(received(asking([video, video])))).toBe("2 videos received");
  });

  test("counts what did not make it", () => {
    expect(shareTitle(received(asking([picture, video]), { failedCount: 1 }))).toBe(
      "2 of 3 files arrived",
    );
  });
});

test("the detail names the file and its size before, and problems after", () => {
  expect(shareDetail(asking([picture]))).toBe("a.jpg, 2 KB");
  expect(shareDetail(received(asking([picture]), { copyError: "busy" }))).toBe(
    "Saved, but the clipboard could not be filled",
  );
});

test("only a text that is one web link counts as a link", () => {
  expect(sharedLink(" https://example.com/a ")).toBe("https://example.com/a");
  expect(sharedLink("see https://example.com")).toBeNull();
  expect(sharedLink("javascript:alert(1)")).toBeNull();
  expect(sharedLink("https://")).toBeNull();
  expect(sharedLink(null)).toBeNull();
});

test("the phone on screen is matched by model, however ADB spells it", () => {
  const device = { serial: "x", model: "Pixel_9" } as ADBDevice;
  expect(isSenderOnScreen(sender, device)).toBe(true);
  expect(isSenderOnScreen({ ...sender, model: "Pixel 8" }, device)).toBe(false);
  expect(isSenderOnScreen({ ...sender, model: null }, device)).toBe(false);
  expect(isSenderOnScreen(sender, null)).toBe(false);
});

test("the picture leaves on the workspace side of the phone and ends in the card", () => {
  const goal = { left: 700, top: 700, width: 56, height: 56 };
  const right = { left: 1100, top: 100, width: 300, height: 600 };
  const left = { left: 60, top: 100, width: 300, height: 600 };
  expect(flightFrames(goal, right, 1440)[1]?.transform).toContain("rotate(-4deg)");
  expect(flightFrames(goal, left, 1440)[1]?.transform).toContain("rotate(4deg)");
  expect(flightFrames(goal, null, 1440).at(-1)?.transform).toContain("translate(0px, 0px)");
});
