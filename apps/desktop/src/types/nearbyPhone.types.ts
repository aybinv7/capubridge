/** A phone on the same Wi-Fi that takes files and text without debugging. */
export interface NearbyPhone {
  fingerprint: string;
  name: string;
  model: string | null;
  lastSeen: number;
  /** `null` until somebody looked. */
  reachable: boolean | null;
  /** Known from a share or a cable, but its owner has not let this computer send there yet. */
  needsAllow?: boolean;
  /** The handset's own serial, once it was connected with debugging. */
  hardware?: string | null;
}

/** What was last copied on this computer. */
export type CopiedContent =
  | { kind: "text"; text: string }
  | { kind: "files"; paths: string[] }
  | { kind: "nothing" };
