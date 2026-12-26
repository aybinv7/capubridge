const FLIGHT_MS = 760;
const GLIDE = "cubic-bezier(0.32, 0.72, 0, 1)";
const START_SIZE_PX = 104;
const EDGE_GAP_PX = 18;

export interface FlightBox {
  left: number;
  top: number;
  width: number;
  height: number;
}

function middle(box: FlightBox) {
  return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
}

/**
 * Where the picture leaves from: beside the phone on screen, on the side the workspace is, or
 * the window's own edge when the phone that shared is not the one being shown.
 */
export function departure(goal: FlightBox, phone: FlightBox | null, windowWidth: number) {
  const target = middle(goal);
  if (!phone) return { x: windowWidth - START_SIZE_PX / 2, y: target.y - 120, side: 1 };
  const source = middle(phone);
  const side = source.x >= target.x ? 1 : -1;
  const edge = side === 1 ? phone.left - EDGE_GAP_PX : phone.left + phone.width + EDGE_GAP_PX;
  return { x: edge - side * (START_SIZE_PX / 2), y: source.y, side };
}

/** The path as offsets from the goal: out of the phone, a slight lean, then into the card. */
export function flightFrames(goal: FlightBox, phone: FlightBox | null, windowWidth: number) {
  const target = middle(goal);
  const start = departure(goal, phone, windowWidth);
  const grown = START_SIZE_PX / Math.max(1, goal.width);
  const dx = start.x - target.x;
  const dy = start.y - target.y;
  return [
    {
      transform: `translate(${dx + start.side * 90}px, ${dy}px) scale(${grown * 0.9})`,
      opacity: 0,
    },
    {
      transform: `translate(${dx - start.side * 34}px, ${dy - 26}px) rotate(${start.side * -4}deg) scale(${grown})`,
      opacity: 1,
      offset: 0.42,
    },
    { transform: "translate(0px, 0px) rotate(0deg) scale(1)", opacity: 1 },
  ];
}

export function prefersStillness(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/**
 * Flies a copy of `preview` from the phone into its place on the card. The card's own preview
 * stays hidden until the copy lands. Resolves when it is over, also when it was interrupted.
 */
export async function handOff(preview: HTMLElement, phone: HTMLElement | null): Promise<void> {
  if (prefersStillness()) return;
  const goal = preview.getBoundingClientRect();
  if (goal.width === 0) return;
  const copy = preview.cloneNode(true) as HTMLElement;
  copy.setAttribute("aria-hidden", "true");
  Object.assign(copy.style, {
    position: "fixed",
    left: `${goal.left}px`,
    top: `${goal.top}px`,
    width: `${goal.width}px`,
    height: `${goal.height}px`,
    margin: "0",
    zIndex: "60",
    pointerEvents: "none",
    visibility: "visible",
    willChange: "transform, opacity",
  });
  document.body.append(copy);
  preview.style.visibility = "hidden";
  const frames = flightFrames(goal, phone?.getBoundingClientRect() ?? null, window.innerWidth);
  try {
    await copy.animate(frames, { duration: FLIGHT_MS, easing: GLIDE, fill: "both" }).finished;
  } catch (error) {
    if (!(error instanceof DOMException && error.name === "AbortError")) throw error;
  } finally {
    copy.remove();
    preview.style.visibility = "";
  }
}
