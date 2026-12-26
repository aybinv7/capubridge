import type { NearbyPhone } from "@/types/nearbyPhone.types";

const MINUTE_MS = 60_000;
const units = new Intl.RelativeTimeFormat("en", { numeric: "auto" });

/** "a moment ago", "20 minutes ago", "3 hours ago", "yesterday". */
export function timeSince(time: number, now: number): string {
  const minutes = Math.round((now - time) / MINUTE_MS);
  if (minutes < 1) return "a moment ago";
  if (minutes < 60) return units.format(-minutes, "minute");
  const hours = Math.round(minutes / 60);
  if (hours < 24) return units.format(-hours, "hour");
  return units.format(-Math.round(hours / 24), "day");
}

export interface PhoneState {
  label: string;
  detail: string | null;
  tone: "ready" | "asleep" | "looking";
}

/** A phone that does not answer may sleep or be elsewhere: nobody can tell the two apart. */
export function describePhone(phone: NearbyPhone, debuggingOff: boolean, now: number): PhoneState {
  if (phone.reachable === null) return { label: "Looking for it", detail: null, tone: "looking" };
  if (!phone.reachable) {
    const detail = `Last seen ${timeSince(phone.lastSeen, now)}`;
    return { label: "Asleep or away", detail, tone: "asleep" };
  }
  const label = debuggingOff ? "Same Wi-Fi, debugging off" : "Same Wi-Fi";
  return { label, detail: null, tone: "ready" };
}
