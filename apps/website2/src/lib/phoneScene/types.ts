/** The desk is rendered twice: once for landscape windows, once for upright ones. */
export type SceneShape = "wide" | "tall";

/** Where the picture is, how it is turned and how wide it is, in scene units. */
export interface Placement {
  at: number[];
  turn: number[];
  width: number;
}

export interface ScreenGeometry {
  matrix: number[];
  size: number[];
}

export interface SceneGeometry {
  aspect: number;
  viewProjection: number[];
  phone: ScreenGeometry;
  laptop: ScreenGeometry;
  flight: { from: Placement; over: Placement; to: Placement };
}

/** Everything that changes while the section scrolls, each from 0 to 1. */
export interface SceneMoment {
  /** The share sheet has slid up on the phone. */
  sheet: number;
  /** "Office PC" is being tapped. */
  tap: number;
  /** The picture's way from the phone to the computer. */
  flight: number;
  /** The sheet says it was sent. */
  sent: number;
  /** The computer's screen has woken up. */
  awake: number;
  /** The picture's window is open on the computer. */
  opened: number;
  /** Capubridge's card has appeared on the computer. */
  card: number;
}
