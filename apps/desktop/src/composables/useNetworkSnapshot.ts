import { useNetworkStore } from "@/modules/network/stores/useNetworkStore";
import type { NetworkEntry } from "@/types/network.types";

/** The requests Network holds right now, for features outside Network that read them once. */
export function useNetworkSnapshot() {
  const store = useNetworkStore();

  function entries(): readonly NetworkEntry[] {
    return store.allEntries;
  }

  return { entries };
}
