import type { ADBDevice } from "@/types/adb.types";
import type { NearbyPhone } from "@/types/nearbyPhone.types";
import type { ShareSender } from "@/types/nearbyShare.types";

function plain(model: string): string {
  return model.toLowerCase().replace(/[^a-z0-9]/g, "");
}

/**
 * Whether the phone on screen is the one that shares. The two arrive by different roads (ADB
 * and the network), so the model name is all they have in common. It only picks where the
 * animation starts.
 */
export function isSenderOnScreen(sender: ShareSender, device: ADBDevice | null): boolean {
  if (!device || !sender.model) return false;
  const model = plain(sender.model);
  return model !== "" && model === plain(device.model);
}

/** Whether the phone that shares is the one standing where a mirrored screen would be. */
export function isSenderInPlace(sender: ShareSender, phone: NearbyPhone | null): boolean {
  if (!phone || sender.name !== phone.name) return false;
  return phone.model === null || sender.model === phone.model;
}
