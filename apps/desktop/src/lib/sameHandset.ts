import type { NearbyPhone } from "@/types/nearbyPhone.types";

/** A device as ADB knows it. */
export interface Handset {
  /** Its own serials, as far as they were learned. */
  hardware: readonly string[];
  model: string;
}

/** ADB writes "Pixel_10_Pro" where the phone itself says "Pixel 10 Pro". */
function modelKey(model: string | null): string {
  return (model ?? "")
    .trim()
    .replaceAll(/[\s_]+/g, "_")
    .toLowerCase();
}

/**
 * Which of `handsets` a phone on the Wi-Fi is. A phone that was once met over ADB is known by its
 * serial. Any other is matched by model, only while a single phone and a single handset have that
 * model: two identical test phones are never mixed up by guesswork.
 */
export function handsetOf<T extends Handset>(
  phone: NearbyPhone,
  handsets: readonly T[],
  phones: readonly NearbyPhone[],
): T | null {
  const { hardware } = phone;
  if (hardware) return handsets.find((handset) => handset.hardware.includes(hardware)) ?? null;
  const model = modelKey(phone.model);
  if (!model || phones.filter((other) => modelKey(other.model) === model).length > 1) return null;
  const alike = handsets.filter((handset) => modelKey(handset.model) === model);
  return alike.length === 1 ? alike[0] : null;
}
