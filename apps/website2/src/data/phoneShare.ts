export type SharedKind = "picture" | "link" | "file";
export type Side = "phone" | "computer";

export const COMPUTER_NAME = "Office PC";

/** One thing to share, with the words Capubridge and its Android app really use for it. */
export interface SharedThing {
  kind: SharedKind;
  label: string;
  receiving: string;
  onComputer: { title: string; detail: string; folder: string | null; clipboard: string | null };
  onPhone: { title: string; detail: string; action: string };
}

export const sharedThings: SharedThing[] = [
  {
    kind: "picture",
    label: "Picture",
    receiving: "Receiving a picture",
    onComputer: {
      title: "Picture copied",
      detail: "Evening.jpg",
      folder: "Evening.jpg",
      clipboard: "Ready to paste",
    },
    onPhone: {
      title: `1 file from ${COMPUTER_NAME}`,
      detail: "Evening.jpg · 55 kB",
      action: "Open",
    },
  },
  {
    kind: "link",
    label: "Link",
    receiving: "Receiving a link",
    onComputer: {
      title: "Link copied",
      detail: "https://capubridge.vercel.app",
      folder: null,
      clipboard: "Ready to paste",
    },
    onPhone: {
      title: `Text copied from ${COMPUTER_NAME}`,
      detail: "https://capubridge.vercel.app",
      action: "Open link",
    },
  },
  {
    kind: "file",
    label: "File",
    receiving: "Receiving a file",
    onComputer: {
      title: "File received",
      detail: "Offer.pdf",
      folder: "Offer.pdf",
      clipboard: null,
    },
    onPhone: {
      title: `1 file from ${COMPUTER_NAME}`,
      detail: "Offer.pdf · 240 kB",
      action: "Open",
    },
  },
];

export const phoneAppSteps = [
  {
    title: "Install it once",
    body: "Open the downloaded file. It does not come from the Play Store, so Android asks whether your browser may install apps.",
  },
  {
    title: "Let your computer receive",
    body: "In Capubridge, open Settings › Devices and turn on Receive from phones.",
  },
  {
    title: "Share anything",
    body: "Pick Capubridge in the share menu of any app. Accept it on the computer, then tap Allow on the phone to send the other way too.",
  },
];

export const phoneAppFacts = [
  { label: "Phone", value: "Android 8 or later to send, Android 10 or later to receive." },
  {
    label: "Computer",
    value: "Capubridge 3.5 or later, on the same Wi-Fi or on the phone's hotspot.",
  },
  { label: "Privacy", value: "The connection is encrypted, and you accept each phone first." },
  {
    label: "Tested on",
    value:
      "Windows. On macOS and Linux, the phone has to allow the computer again after Capubridge restarts.",
  },
];
