<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useTemplateRef, watch } from "vue";
import { FolderOpen, X } from "lucide-vue-next";
import { Button, Checkbox } from "@capubridge/cladd";
import { toast } from "@/lib/toast";
import { invokeCommand } from "@/runtime/ipc";
import IconAction from "@/shared/components/presentation/IconAction.vue";
import { share } from "@/shared/format/numbers";
import { handOff } from "./handOff";
import { isFinished, type ShareCard } from "./shareCards";
import { shareDetail, sharedLink, shareTitle } from "./shareCopy";
import SharePreview from "./SharePreview.vue";
import { useSelfDismiss } from "./useSelfDismiss";

/** One share from a phone, from the question to what arrived. */
const props = defineProps<{
  card: ShareCard;
  /** The phone on screen, when it is the one that shares. */
  phone: () => HTMLElement | null;
}>();
const emit = defineEmits<{
  accept: [trust: boolean];
  decline: [];
  cancel: [];
  dismiss: [];
}>();

const preview = useTemplateRef<InstanceType<typeof SharePreview>>("preview");
const trust = ref(false);
const pointerInside = ref(false);
const focusInside = ref(false);

const title = computed(() => shareTitle(props.card));
const detail = computed(() => shareDetail(props.card));
const percent = computed(() =>
  props.card.phase === "receiving" ? share(props.card.receivedBytes, props.card.totalBytes) : null,
);
const link = computed(() => (props.card.phase === "arrived" ? sharedLink(props.card.text) : null));
const firstPath = computed(() =>
  props.card.phase === "arrived" ? (props.card.arrived[0]?.path ?? null) : null,
);

useSelfDismiss(
  computed(() => isFinished(props.card)),
  computed(() => pointerInside.value || focusInside.value),
  () => emit("dismiss"),
);

async function land() {
  await nextTick();
  const element = preview.value?.$el as HTMLElement | undefined;
  if (element) await handOff(element, props.phone());
}

watch(
  () => props.card.phase,
  (phase) => {
    if (phase === "arrived") void land();
  },
);
onMounted(() => {
  if (props.card.phase === "arrived") void land();
});

async function showInFolder() {
  if (!firstPath.value) return;
  try {
    await invokeCommand("show_in_folder", { path: firstPath.value });
  } catch (error) {
    toast.error("The folder did not open", { description: String(error) });
  }
}

async function openLink() {
  if (!link.value) return;
  try {
    await invokeCommand("nearby_share_open_link", { url: link.value });
  } catch (error) {
    toast.error("The link did not open", { description: String(error) });
  }
}
</script>

<template>
  <article
    class="pointer-events-auto relative flex w-80 flex-col gap-3 overflow-hidden rounded-surface bg-popover p-2.5 shadow-float ring-1 ring-border-subtle"
    :aria-label="title"
    @pointerenter="pointerInside = true"
    @pointerleave="pointerInside = false"
    @focusin="focusInside = true"
    @focusout="focusInside = false"
  >
    <div class="flex items-center gap-3">
      <SharePreview ref="preview" :card="props.card" />
      <div class="flex min-w-0 flex-1 flex-col gap-0.5">
        <p class="text-xs text-balance text-foreground">{{ title }}</p>
        <p
          class="text-2xs break-words text-muted-foreground"
          :class="props.card.text !== null ? 'line-clamp-2' : 'truncate'"
          :title="detail"
        >
          {{ detail }}
        </p>
      </div>
      <IconAction
        v-if="props.card.phase === 'arrived' && firstPath"
        label="Show in folder"
        size="sm"
        position="top"
        class="shrink-0"
        @click="showInFolder"
      >
        <FolderOpen :stroke-width="1.8" />
      </IconAction>
      <Button v-if="link" size="xs" class="shrink-0" @click="openLink">Open</Button>
      <IconAction
        v-if="props.card.phase !== 'asking'"
        :label="props.card.phase === 'receiving' ? 'Stop receiving' : 'Close'"
        size="sm"
        position="top"
        class="shrink-0 self-start"
        @click="props.card.phase === 'receiving' ? emit('cancel') : emit('dismiss')"
      >
        <X :stroke-width="1.8" />
      </IconAction>
    </div>

    <div v-if="props.card.phase === 'asking'" class="flex flex-col gap-2.5">
      <label
        v-if="props.card.sender.recognisable"
        class="flex items-center gap-2 text-2xs text-muted-foreground"
      >
        <Checkbox as="span" size="xs" :checked="trust" @update:checked="trust = $event" />
        Always accept from this phone
      </label>
      <div class="flex gap-2">
        <Button
          size="sm"
          variant="solid-fill"
          color="brand"
          class="flex-1"
          @click="emit('accept', trust)"
        >
          Accept
        </Button>
        <Button size="sm" class="flex-1" @click="emit('decline')">Decline</Button>
      </div>
    </div>

    <div
      v-if="props.card.phase === 'receiving' && props.card.text === null"
      class="absolute inset-x-0 bottom-0 h-0.5 bg-surface-cut"
      role="progressbar"
      :aria-label="title"
      :aria-valuenow="Math.round(percent ?? 0)"
      aria-valuemin="0"
      aria-valuemax="100"
    >
      <div
        class="h-full origin-left bg-brand transition-transform duration-120 ease-linear motion-reduce:transition-none"
        :style="{ transform: `scaleX(${(percent ?? 0) / 100})` }"
      />
    </div>
  </article>
</template>
