import { describe, expect, test } from "vite-plus/test";
import type { NearbyShareEvent, ShareSender } from "@/types/nearbyShare.types";
import { acceptCard, applyShareEvent, MAX_CARDS, type ShareCard } from "../shareCards";

const sender: ShareSender = { name: "Pixel", model: "Pixel 9", recognisable: true, trusted: false };

function offered(id: string, needsAnswer = true): NearbyShareEvent {
  return {
    kind: "offered",
    id,
    sender,
    text: null,
    files: [{ name: "a.jpg", size: 10, kind: "picture" }],
    fileCount: 1,
    totalBytes: 10,
    needsAnswer,
  };
}

function arrived(id: string): NearbyShareEvent {
  return {
    kind: "arrived",
    id,
    text: null,
    files: [{ name: "a.jpg", path: "C:/a.jpg", size: 10, kind: "picture", thumbnail: null }],
    failedCount: 0,
    copied: "picture",
    copyError: null,
  };
}

function play(...events: NearbyShareEvent[]): ShareCard[] {
  return events.reduce<ShareCard[]>(applyShareEvent, []);
}

describe("applyShareEvent", () => {
  test("a new phone is asked about, a trusted one is not", () => {
    expect(play(offered("a"))[0]?.phase).toBe("asking");
    expect(play(offered("a", false))[0]?.phase).toBe("receiving");
  });

  test("goes from the question to what arrived", () => {
    let cards = acceptCard(play(offered("a")), "a");
    cards = applyShareEvent(cards, {
      kind: "progress",
      id: "a",
      receivedBytes: 4,
      totalBytes: 10,
    });
    expect(cards[0]).toMatchObject({ phase: "receiving", receivedBytes: 4 });
    expect(applyShareEvent(cards, arrived("a"))[0]).toMatchObject({
      phase: "arrived",
      copied: "picture",
    });
  });

  test("late progress never reopens a finished share", () => {
    const late: NearbyShareEvent = { kind: "progress", id: "a", receivedBytes: 1, totalBytes: 10 };
    expect(play(offered("a", false), arrived("a"), late)[0]?.phase).toBe("arrived");
  });

  test("what the person ended disappears; what broke says so", () => {
    expect(play(offered("a"), { kind: "closed", id: "a", reason: "declined" })).toEqual([]);
    expect(play(offered("a"), { kind: "closed", id: "a", reason: "cancelledByPhone" })).toEqual([]);
    const failed = play(offered("a", false), { kind: "closed", id: "a", reason: "failed" });
    expect(failed[0]).toMatchObject({ phase: "stopped", reason: "failed" });
  });

  test("finished shares make room, unanswered ones never do", () => {
    const finished = play(offered("old", false), arrived("old"));
    const ids = ["a", "b", "c", "d"];
    const cards = ids.reduce((all, id) => applyShareEvent(all, offered(id)), finished);
    expect(cards.map((card) => card.id)).toEqual(ids);
    expect(cards).toHaveLength(MAX_CARDS);
    expect(applyShareEvent(cards, offered("e"))).toHaveLength(MAX_CARDS + 1);
  });
});
