import { formatBytes } from "@/shared/format/numbers";
import type { OfferedFile, SharedFileKind } from "@/types/nearbyShare.types";
import type { ArrivedCard, ShareCard } from "./shareCards";

const ONE: Record<SharedFileKind, string> = {
  picture: "a picture",
  video: "a video",
  audio: "a sound file",
  text: "a file",
  other: "a file",
};

const MANY: Record<SharedFileKind, string> = {
  picture: "pictures",
  video: "videos",
  audio: "sound files",
  text: "files",
  other: "files",
};

function commonKind(files: OfferedFile[]): SharedFileKind {
  const [first] = files;
  return first && files.every((file) => file.kind === first.kind) ? first.kind : "other";
}

/** The whole shared text when it is one web link. */
export function sharedLink(text: string | null): string | null {
  const candidate = text?.trim() ?? "";
  if (!/^https?:\/\/\S+$/i.test(candidate)) return null;
  try {
    return new URL(candidate).href;
  } catch {
    return null;
  }
}

/** "a picture", "3 videos", "a link"… */
export function describeShare(card: ShareCard): string {
  if (card.text !== null) return sharedLink(card.text) ? "a link" : "a text";
  const kind = commonKind(card.files);
  return card.fileCount === 1 ? ONE[kind] : `${card.fileCount} ${MANY[kind]}`;
}

function capitalised(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function withoutArticle(text: string): string {
  return capitalised(text.replace(/^an? /, ""));
}

function arrivedTitle(card: ArrivedCard): string {
  const what = withoutArticle(describeShare(card));
  if (card.failedCount > 0) {
    return `${card.arrived.length} of ${card.arrived.length + card.failedCount} files arrived`;
  }
  return card.copied ? `${what} copied` : `${what} received`;
}

export function shareTitle(card: ShareCard): string {
  switch (card.phase) {
    case "asking":
      return `${card.sender.name} wants to share ${describeShare(card)}`;
    case "receiving":
      return `Receiving ${describeShare(card)}`;
    case "arrived":
      return arrivedTitle(card);
    case "stopped":
      return card.reason === "expired" ? "The share ran out of time" : "Nothing arrived";
  }
}

function fileLine(card: ShareCard): string {
  const [first] = card.files;
  const size = formatBytes(card.totalBytes);
  return card.fileCount === 1 && first ? `${first.name}, ${size}` : size;
}

export function shareDetail(card: ShareCard): string {
  if (card.phase === "stopped") {
    if (card.reason === "failed") return `The connection to ${card.sender.name} was lost`;
    return `From ${card.sender.name}`;
  }
  if (card.text !== null) return card.text.trim();
  if (card.phase === "arrived") {
    if (card.copyError) return "Saved, but the clipboard could not be filled";
    const [first] = card.arrived;
    return card.arrived.length === 1 && first ? first.name : `From ${card.sender.name}`;
  }
  return fileLine(card);
}
