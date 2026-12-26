<script setup lang="ts">
import { computed, onMounted } from "vue";
import { Smartphone, Trash2, TriangleAlert } from "lucide-vue-next";
import { Button, Switch } from "@capubridge/cladd";
import { useNearbyPhonesStore } from "@/stores/nearbyPhones.store";
import { useNearbyShareStore } from "@/stores/nearbyShare.store";
import IconAction from "@/shared/components/presentation/IconAction.vue";
import SettingsCard from "../components/SettingsCard.vue";
import SettingsRow from "../components/SettingsRow.vue";
import GetPhoneApp from "./GetPhoneApp.vue";

const nearbyShare = useNearbyShareStore();
const nearbyPhones = useNearbyPhonesStore();

const onlyReceiving = computed(() => {
  const trusted = new Set(nearbyShare.trusted.map((phone) => phone.fingerprint));
  return nearbyPhones.phones.filter((phone) => !trusted.has(phone.fingerprint));
});

/** Receiving is on, but no phone ever shared here: most likely none has the app yet. */
const needsPhoneApp = computed(
  () => nearbyShare.enabled && !nearbyShare.trusted.length && !nearbyPhones.phones.length,
);

const dateFormat = new Intl.DateTimeFormat(undefined, { dateStyle: "medium" });

onMounted(() => void nearbyShare.refresh());
</script>

<template>
  <SettingsCard
    title="Sharing with your phone"
    description="Files, pictures and text go both ways over Wi-Fi. No cable, no debugging."
  >
    <SettingsRow
      label="Receive from phones"
      description="Phones on the same network can find this computer. Each new phone has to be accepted first."
    >
      <Switch
        size="sm"
        aria-label="Receive from phones"
        :model-value="nearbyShare.enabled"
        :disabled="nearbyShare.switching || !nearbyShare.status"
        @update:model-value="nearbyShare.setEnabled($event)"
      />
    </SettingsRow>

    <GetPhoneApp :wanted="needsPhoneApp" />

    <template v-if="nearbyShare.enabled && nearbyShare.status">
      <p
        v-if="nearbyShare.status.problem"
        class="flex items-start gap-2 px-3.5 py-3 text-2xs text-muted-foreground"
        role="alert"
      >
        <TriangleAlert :size="12" class="mt-0.5 shrink-0 text-warning" aria-hidden="true" />
        {{ nearbyShare.status.problem }}
      </p>
      <SettingsRow label="Shown on your phone as">
        <span class="text-2xs text-muted-foreground">{{ nearbyShare.status.name }}</span>
      </SettingsRow>
      <SettingsRow label="Saved in" :description="nearbyShare.status.folder">
        <Button size="xs" @click="nearbyShare.openFolder()">Open folder</Button>
      </SettingsRow>
      <div
        v-for="phone in nearbyShare.trusted"
        :key="phone.fingerprint"
        class="flex min-h-12 items-center gap-3 px-3.5 py-2"
      >
        <Smartphone :size="14" :stroke-width="1.7" class="shrink-0 text-muted-foreground" />
        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
          <span class="truncate text-xs text-foreground">{{ phone.name }}</span>
          <span class="text-2xs text-[var(--fg-subtle)]">
            Always accepted since {{ dateFormat.format(phone.trustedAt) }}
          </span>
        </span>
        <IconAction
          :label="`Ask again for ${phone.name}`"
          size="sm"
          @click="nearbyShare.forget(phone.fingerprint)"
        >
          <Trash2 :stroke-width="1.8" />
        </IconAction>
      </div>
      <div
        v-for="phone in onlyReceiving"
        :key="phone.fingerprint"
        class="flex min-h-12 items-center gap-3 px-3.5 py-2"
      >
        <Smartphone :size="14" :stroke-width="1.7" class="shrink-0 text-muted-foreground" />
        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
          <span class="truncate text-xs text-foreground">{{ phone.name }}</span>
          <span class="text-2xs text-[var(--fg-subtle)]">
            {{ phone.needsAllow ? "One step left on the phone" : "Takes files from this computer" }}
          </span>
        </span>
        <IconAction
          :label="`Forget ${phone.name}`"
          size="sm"
          @click="nearbyShare.forget(phone.fingerprint)"
        >
          <Trash2 :stroke-width="1.8" />
        </IconAction>
      </div>
    </template>
  </SettingsCard>
</template>
