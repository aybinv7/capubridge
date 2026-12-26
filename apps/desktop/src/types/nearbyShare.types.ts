export type SharedFileKind = "picture" | "video" | "audio" | "text" | "other";

export interface TrustedPhone {
  fingerprint: string;
  name: string;
  trustedAt: number;
}

/** Whether this computer receives from phones on the same network, and from whom. */
export interface NearbyShareStatus {
  enabled: boolean;
  listening: boolean;
  /** The name phones see. */
  name: string;
  folder: string;
  usualPort: boolean;
  problem: string | null;
  trusted: TrustedPhone[];
}

export interface ShareSender {
  name: string;
  model: string | null;
  /** The phone proved who it is, so it can be trusted from now on. */
  recognisable: boolean;
  trusted: boolean;
}

export interface OfferedFile {
  name: string;
  size: number;
  kind: SharedFileKind;
}

export interface ArrivedFile extends OfferedFile {
  path: string;
  thumbnail: string | null;
}

export type CopiedAs = "text" | "picture" | "file";

export type ShareCloseReason =
  | "declined"
  | "cancelledByPhone"
  | "cancelledHere"
  | "expired"
  | "failed";

export type NearbyShareEvent =
  | {
      kind: "offered";
      id: string;
      sender: ShareSender;
      text: string | null;
      files: OfferedFile[];
      fileCount: number;
      totalBytes: number;
      needsAnswer: boolean;
    }
  | { kind: "progress"; id: string; receivedBytes: number; totalBytes: number }
  | {
      kind: "arrived";
      id: string;
      text: string | null;
      files: ArrivedFile[];
      failedCount: number;
      copied: CopiedAs | null;
      copyError: string | null;
    }
  | { kind: "closed"; id: string; reason: ShareCloseReason };
