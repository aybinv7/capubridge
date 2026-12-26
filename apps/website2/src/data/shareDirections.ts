export const shareWays = [
  { id: "toComputer", title: "To your computer", how: "Pick Capubridge in the share menu." },
  { id: "toPhone", title: "To your phone", how: "Drop it on your phone in Capubridge." },
] as const;

export type ShareWay = (typeof shareWays)[number]["id"];

/** What the receiving side does with each kind of thing, as the released apps do it. */
export const shareResults: { what: string; arrives: Record<ShareWay, string> }[] = [
  {
    what: "Pictures",
    arrives: {
      toComputer: "Send one and it is ready to paste. All of them are saved in Downloads.",
      toPhone: "Shown right away, one tap from opening.",
    },
  },
  {
    what: "Files",
    arrives: {
      toComputer: "Saved in Downloads, one click from their folder.",
      toPhone: "Saved in Downloads, one tap from opening.",
    },
  },
  {
    what: "Links and text",
    arrives: {
      toComputer: "Copied. A link also gets an Open button.",
      toPhone: "Copied. A link also gets an Open button.",
    },
  },
];
