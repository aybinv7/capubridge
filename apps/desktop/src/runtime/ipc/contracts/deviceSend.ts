import type { IpcCommand } from "@/runtime/ipc/contracts/common";
import type { DeviceSendReport } from "@/types/deviceSend.types";

export interface DeviceSendCommandMap {
  device_send_files: IpcCommand<{ id: string; serial: string; paths: string[] }, DeviceSendReport>;
  device_send_stop: IpcCommand<{ id: string }, void>;
}
