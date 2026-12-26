import { FolderDown, Smartphone } from "lucide-vue-next";
import { useCommandProvider } from "@/composables/useCommandProvider";
import { useNearbyShareStore } from "@/stores/nearbyShare.store";

/** Palette entries to turn receiving on or off and to reach what arrived. */
export function useSharingCommands() {
  const nearbyShare = useNearbyShareStore();

  useCommandProvider("global.sharing", () => [
    {
      id: "sharing.toggle",
      title: nearbyShare.enabled ? "Stop receiving from phones" : "Receive from phones over Wi-Fi",
      group: "Devices" as const,
      icon: Smartphone,
      keywords: ["share", "nearby", "wifi", "file", "picture", "clipboard", "helper", "transfer"],
      run: () => nearbyShare.setEnabled(!nearbyShare.enabled),
    },
    {
      id: "sharing.open-folder",
      title: "Open the folder of shared files",
      group: "Devices" as const,
      icon: FolderDown,
      keywords: ["share", "downloads", "received", "phone"],
      run: () => nearbyShare.openFolder(),
    },
  ]);
}
