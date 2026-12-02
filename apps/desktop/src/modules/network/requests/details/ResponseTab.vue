<script setup lang="ts">
import { computed, toRef } from "vue";
import type { NetworkEntry } from "@/types/network.types";
import { requestName } from "../requestNames";
import BodyView from "@/shared/http/BodyView.vue";
import DetailsState from "@/shared/http/DetailsState.vue";
import { responseContent, type RawBody } from "@/shared/http/bodyContent";
import { useBodyContent } from "@/shared/http/useBodyContent";
import { NETWORK_WRAP_KEY } from "./bodyViewer";
import { describeBodyReadError } from "./bodyReadError";

const props = defineProps<{
  entry: NetworkEntry;
  body: RawBody | null | undefined;
  loading: boolean;
  error: unknown;
  findSignal: number;
}>();

const emit = defineEmits<{ retry: []; copyBase64: [] }>();

const cacheKey = computed(() => `${props.entry.requestId}@${props.entry.startTimestamp}:response`);
const { content, formatting } = useBodyContent(
  toRef(props, "body"),
  cacheKey,
  (raw) => raw.body.length,
  (raw) => responseContent(raw, props.entry.mimeType),
);
const problem = computed(() =>
  props.error ? describeBodyReadError(props.error, "response") : null,
);
</script>

<template>
  <DetailsState v-if="props.entry.isWebSocket" title="No response body for a WebSocket" />
  <DetailsState
    v-else-if="props.entry.state === 'failed'"
    :title="
      props.entry.interrupted
        ? 'No response: capture restarted first'
        : 'No response: the request failed'
    "
  />
  <DetailsState
    v-else-if="props.entry.state !== 'finished'"
    loading
    title="Waiting for the response"
  />
  <DetailsState v-else-if="props.loading && !props.body" loading title="Reading the response" />
  <DetailsState
    v-else-if="problem"
    tone="error"
    :title="problem.title"
    :text="problem.text"
    :detail="problem.detail"
    :action-label="problem.retryable ? 'Try again' : undefined"
    @action="emit('retry')"
  />
  <DetailsState v-else-if="formatting" loading title="Formatting the response" />
  <BodyView
    v-else-if="content"
    :content="content"
    :name="requestName(props.entry.url)"
    empty-title="The response has no body"
    :find-signal="props.findSignal"
    find-label="Find in the response"
    :wrap-storage-key="NETWORK_WRAP_KEY"
    @copy-base64="emit('copyBase64')"
  />
</template>
