/** Where a send goes: over ADB, or over Wi-Fi to a phone without debugging. */
export type SendDestination =
  | { kind: "adb"; serial: string }
  | { kind: "nearby"; fingerprint: string };

/** What came of copying a drop into the phone's Downloads. */
export interface DeviceSendReport {
  stopped: boolean;
  sentCount: number;
  fileCount: number;
  totalBytes: number;
  /** What was dropped, under the names it has on the phone. */
  names: string[];
  /** Files this computer could not read. */
  unreadable: string[];
  /** Our helper on the phone shows what arrived, ready to open. */
  shownOnPhone: boolean;
}

export interface DeviceSendProgressEvent {
  id: string;
  sentBytes: number;
  totalBytes: number;
}
