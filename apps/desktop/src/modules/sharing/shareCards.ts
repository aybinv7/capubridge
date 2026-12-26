import type {
  ArrivedFile,
  CopiedAs,
  NearbyShareEvent,
  OfferedFile,
  ShareSender,
} from "@/types/nearbyShare.types";

/** The most cards on screen; the oldest finished ones make room for new ones. */
export const MAX_CARDS = 4;

interface CardBase {
  id: string;
  sender: ShareSender;
  text: string | null;
  files: OfferedFile[];
  fileCount: number;
  totalBytes: number;
}

export interface AskingCard extends CardBase {
  phase: "asking";
}

export interface ReceivingCard extends CardBase {
  phase: "receiving";
  receivedBytes: number;
}

export interface ArrivedCard extends CardBase {
  phase: "arrived";
  arrived: ArrivedFile[];
  failedCount: number;
  copied: CopiedAs | null;
  copyError: string | null;
}

export interface StoppedCard extends CardBase {
  phase: "stopped";
  reason: "cancelledByPhone" | "expired" | "failed";
}

export type ShareCard = AskingCard | ReceivingCard | ArrivedCard | StoppedCard;

function base(card: ShareCard): CardBase {
  const { id, sender, text, files, fileCount, totalBytes } = card;
  return { id, sender, text, files, fileCount, totalBytes };
}

export function isFinished(card: ShareCard): boolean {
  return card.phase === "arrived" || card.phase === "stopped";
}

function withRoom(cards: ShareCard[]): ShareCard[] {
  let extra = cards.length - MAX_CARDS;
  if (extra <= 0) return cards;
  return cards.filter((card) => {
    if (extra <= 0 || !isFinished(card)) return true;
    extra -= 1;
    return false;
  });
}

function replace(
  cards: ShareCard[],
  id: string,
  next: (card: ShareCard) => ShareCard | null,
): ShareCard[] {
  return cards.flatMap((card) => {
    if (card.id !== id) return [card];
    const replaced = next(card);
    return replaced ? [replaced] : [];
  });
}

/** Moves an accepted card on at once, without waiting for the first bytes. */
export function acceptCard(cards: ShareCard[], id: string): ShareCard[] {
  return replace(cards, id, (card) =>
    card.phase === "asking" ? { ...base(card), phase: "receiving", receivedBytes: 0 } : card,
  );
}

/** The cards after one event from the receiver, oldest first. */
export function applyShareEvent(cards: ShareCard[], event: NearbyShareEvent): ShareCard[] {
  switch (event.kind) {
    case "offered": {
      const { id, sender, text, files, fileCount, totalBytes, needsAnswer } = event;
      const offer = { id, sender, text, files, fileCount, totalBytes };
      const card: ShareCard = needsAnswer
        ? { ...offer, phase: "asking" }
        : { ...offer, phase: "receiving", receivedBytes: 0 };
      return withRoom([...cards.filter((other) => other.id !== id), card]);
    }
    case "progress":
      return replace(cards, event.id, (card) =>
        card.phase === "receiving" ? { ...card, receivedBytes: event.receivedBytes } : card,
      );
    case "arrived":
      return replace(cards, event.id, (card) => ({
        ...base(card),
        text: event.text,
        phase: "arrived",
        arrived: event.files,
        failedCount: event.failedCount,
        copied: event.copied,
        copyError: event.copyError,
      }));
    case "closed": {
      const { reason } = event;
      if (reason === "declined" || reason === "cancelledHere") {
        return cards.filter((card) => card.id !== event.id);
      }
      return replace(cards, event.id, (card) => {
        if (card.phase === "asking" && reason === "cancelledByPhone") return null;
        return { ...base(card), phase: "stopped", reason };
      });
    }
  }
}
