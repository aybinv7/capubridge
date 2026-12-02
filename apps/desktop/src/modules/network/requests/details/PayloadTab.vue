<script setup lang="ts">
import { computed, ref, toRef } from "vue";
import type { NetworkEntry } from "@/types/network.types";
import { requestName } from "../requestNames";
import BodyView from "@/shared/http/BodyView.vue";
import DetailsSection from "@/shared/http/DetailsSection.vue";
import DetailsState from "@/shared/http/DetailsState.vue";
import KeyValueList, { type KeyValueRow } from "@/shared/http/KeyValueList.vue";
import { payloadContent } from "@/shared/http/bodyContent";
import { findHeader } from "./cookies";
import { queryParameters } from "./queryParameters";
import { useBodyContent } from "@/shared/http/useBodyContent";
import { NETWORK_WRAP_KEY } from "./bodyViewer";
import { describeBodyReadError } from "./bodyReadError";

const props = defineProps<{
  entry: NetworkEntry;
  body: string | undefined;
  loading: boolean;
  error: unknown;
  findSignal: number;
}>();

const emit = defineEmits<{ retry: [] }>();

const queryOpen = ref(true);
const query = computed<KeyValueRow[]>(() =>
  queryParameters(props.entry.url).map(([key, value]) => ({ key, value })),
);
const cacheKey = computed(() => `${props.entry.requestId}@${props.entry.startTimestamp}:payload`);
const { content, formatting } = useBodyContent(
  toRef(props, "body"),
  cacheKey,
  (text) => text.length,
  (text) => payloadContent(text, findHeader(props.entry.requestHeaders, "content-type")),
);
const problem = computed(() =>
  props.error ? describeBodyReadError(props.error, "request") : null,
);
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div
      v-if="query.length"
      class="shrink-0 overflow-y-auto border-b border-border-subtle p-4"
      :class="props.entry.hasPostData ? 'max-h-[40%]' : 'min-h-0 flex-1'"
    >
      <DetailsSection
        title="Query parameters"
        :count="query.length"
        :open="queryOpen"
        @toggle="queryOpen = !queryOpen"
      >
        <KeyValueList :rows="query" mono />
      </DetailsSection>
    </div>
    <div v-if="props.entry.hasPostData || !query.length" class="min-h-0 flex-1">
      <DetailsState v-if="!props.entry.hasPostData" title="No payload" />
      <DetailsState
        v-else-if="props.loading && props.body === undefined"
        loading
        title="Reading the body"
      />
      <DetailsState
        v-else-if="problem"
        tone="error"
        :title="problem.title"
        :text="problem.text"
        :detail="problem.detail"
        :action-label="problem.retryable ? 'Try again' : undefined"
        @action="emit('retry')"
      />
      <DetailsState v-else-if="formatting" loading title="Formatting the body" />
      <BodyView
        v-else-if="content"
        :content="content"
        :name="requestName(props.entry.url)"
        empty-title="The body is empty"
        :find-signal="props.findSignal"
        find-label="Find in the body"
        :wrap-storage-key="NETWORK_WRAP_KEY"
      />
    </div>
  </div>
</template>
