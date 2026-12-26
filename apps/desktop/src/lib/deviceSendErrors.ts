const KNOWN: [RegExp, string][] = [
  [/no space left|phone-full/i, "The phone has no space left"],
  [/sharing-off/, "Turn on “Receive from phones” in Settings first"],
  [/phone-not-allowed/, "The phone no longer lets this computer send"],
  [/phone-busy/, "The phone is receiving something else"],
  [/phone-asleep/, "The phone does not answer"],
  [
    /phone-lost|device not found|device offline|unauthorized|no devices|connection|broken pipe|fill whole buffer/i,
    "The phone is no longer connected",
  ],
  [/permission denied|read-only file system/i, "The phone did not allow saving to Downloads"],
];

function textOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Why a send failed, in words for the person who dropped the files. */
export function explainSendError(error: unknown): string {
  const text = textOf(error);
  return KNOWN.find(([pattern]) => pattern.test(text))?.[1] ?? text;
}

/** Whether the phone took nothing yet and will once it is awake or done with something else. */
export function canWaitForPhone(error: unknown): boolean {
  return /phone-asleep|phone-busy/.test(textOf(error));
}
