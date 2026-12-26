import type { IpcCommand } from "@/runtime/ipc/contracts/common";
import type { DeviceSendReport } from "@/types/deviceSend.types";
import type { CopiedContent, NearbyPhone, PhoneAppDownload } from "@/types/nearbyPhone.types";

export interface NearbyPhonesCommandMap {
  phone_helper_meet: IpcCommand<{ serial: string }, boolean>;
  phone_helper_download: IpcCommand<undefined, PhoneAppDownload>;
  nearby_phones: IpcCommand<{ look: boolean }, NearbyPhone[]>;
  nearby_phone_send_files: IpcCommand<
    { id: string; fingerprint: string; paths: string[] },
    DeviceSendReport
  >;
  nearby_phone_send_text: IpcCommand<{ fingerprint: string; text: string }, void>;
  copied_on_this_computer: IpcCommand<undefined, CopiedContent>;
}
