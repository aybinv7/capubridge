import type { IpcCommand } from "@/runtime/ipc/contracts/common";
import type { NearbyShareStatus } from "@/types/nearbyShare.types";

export interface NearbyShareCommandMap {
  nearby_share_status: IpcCommand<undefined, NearbyShareStatus>;
  nearby_share_set_enabled: IpcCommand<{ enabled: boolean }, NearbyShareStatus>;
  nearby_share_answer: IpcCommand<{ id: string; accept: boolean; trustAs: string | null }, boolean>;
  nearby_share_cancel: IpcCommand<{ id: string }, void>;
  nearby_share_forget: IpcCommand<{ fingerprint: string }, NearbyShareStatus>;
  nearby_share_open_folder: IpcCommand<undefined, void>;
  nearby_share_open_link: IpcCommand<{ url: string }, void>;
}
