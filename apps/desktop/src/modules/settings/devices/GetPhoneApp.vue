<script setup lang="ts">
import { computed, ref } from "vue";
import { useQuery } from "@tanstack/vue-query";
import { QrCode } from "lucide-vue-next";
import { Button, CollapsiblePanel, CollapsibleRoot, Spinner } from "@capubridge/cladd";
import { invokeCommand } from "@/runtime/ipc";
import CopyAction from "@/shared/components/presentation/CopyAction.vue";
import QrCodeImage from "@/shared/components/presentation/QrCodeImage.vue";
import SettingsRow from "../components/SettingsRow.vue";

const STEPS = [
  "Scan this with the phone's camera and open the link.",
  "Open the file it downloads. Android asks once whether your browser may install apps.",
  "Share a picture, file or text from any app and pick Capubridge.",
];

/** `wanted` opens the code by itself, for as long as nobody closed it. */
const props = defineProps<{ wanted: boolean }>();

const chosen = ref<boolean | null>(null);
const open = computed(() => chosen.value ?? props.wanted);

const { data: download, error } = useQuery({
  queryKey: ["phone-app-download"],
  queryFn: () => invokeCommand("phone_helper_download"),
  enabled: open,
  staleTime: Infinity,
});
</script>

<template>
  <CollapsibleRoot :open="open">
    <SettingsRow
      label="Capubridge for Android"
      description="The small app a phone needs to share with this computer. Android 8 or later."
    >
      <Button size="xs" content-class-name="gap-1.5" :aria-expanded="open" @click="chosen = !open">
        <QrCode :size="12" aria-hidden="true" />
        {{ open ? "Hide the code" : "Get the phone app" }}
      </Button>
    </SettingsRow>
    <CollapsiblePanel>
      <div class="flex items-center gap-5 px-3.5 pt-1 pb-4">
        <div
          class="flex size-36 shrink-0 items-center justify-center rounded-well bg-white p-1 shadow-bevel"
        >
          <QrCodeImage
            v-if="download"
            :matrix="download.qr"
            label="QR code to download Capubridge for Android"
          />
          <p v-else-if="error" class="p-2 text-center text-2xs text-black" role="alert">
            The code could not be drawn
          </p>
          <Spinner v-else size="sm" class="text-black" />
        </div>
        <div class="flex min-w-0 flex-1 flex-col gap-3">
          <ol class="flex flex-col gap-2">
            <li v-for="(step, index) in STEPS" :key="step" class="flex items-baseline gap-2.5">
              <span
                class="font-mono text-2xs text-[var(--fg-subtle)] tabular-nums"
                aria-hidden="true"
              >
                {{ index + 1 }}
              </span>
              <span class="text-xs text-muted-foreground">{{ step }}</span>
            </li>
          </ol>
          <p v-if="download" class="flex min-w-0 items-center gap-1 pl-4">
            <span
              class="truncate font-mono text-2xs text-[var(--fg-subtle)]"
              :title="download.link"
            >
              {{ download.link }}
            </span>
            <CopyAction :value="download.link" label="Copy the link" />
          </p>
        </div>
      </div>
    </CollapsiblePanel>
  </CollapsibleRoot>
</template>
