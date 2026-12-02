<script setup lang="ts">
import { computed } from "vue";
import { X } from "lucide-vue-next";
import {
  Button,
  Dialog,
  Input,
  Segmented,
  SegmentedButton,
  Switch,
  Textarea,
} from "@capubridge/cladd";
import KeyCaps from "@/components/command/KeyCaps.vue";
import { bindingTokens } from "@/lib/commands/keymap";
import { REPORT_KINDS, reportKind } from "./reportKinds";
import { attachmentRows, environmentDetail } from "./attachmentRows";
import ReportAttachmentRow from "./ReportAttachmentRow.vue";
import { useReportStore } from "./stores/useReportStore";

const report = useReportStore();

const kind = computed(() => reportKind(report.form.kind));
const rows = computed(() => (report.snapshot ? attachmentRows(report.snapshot) : []));
const environmentLine = computed(() =>
  environmentDetail(report.environment, report.environmentError),
);
const submitKeys = bindingTokens("mod+enter");
const statusLine = computed(() => {
  if (report.saveError) return report.saveError;
  if (report.canSend)
    return report.uploadHost
      ? `Goes to ${report.uploadHost}, with what is ticked above.`
      : "Goes to the team, with what is ticked above.";
  if (report.sendOffReason)
    return `Sending is off: ${report.sendOffReason}. Save it and send the file.`;
  return "Saved as a .zip you send with your message.";
});

function submit() {
  void (report.canSend ? report.sendReport() : report.saveReport());
}
</script>

<template>
  <Dialog
    v-model:open="report.open"
    :aria-label="kind.heading"
    data-overlay
    class="w-[520px] max-w-[calc(100vw-48px)]"
    content-class-name="flex flex-col gap-0 p-0"
  >
    <div class="contents" @keydown.ctrl.enter.prevent="submit" @keydown.meta.enter.prevent="submit">
      <header class="flex items-center justify-between gap-3 px-5 pt-5 pb-3">
        <h2 class="text-sm font-medium text-foreground">{{ kind.heading }}</h2>
        <Segmented size="xs" active-variant="solid" aria-label="What this is">
          <SegmentedButton
            v-for="option in REPORT_KINDS"
            :key="option.value"
            :active="report.form.kind === option.value"
            content-class-name="px-2.5"
            @click="report.setKind(option.value)"
          >
            {{ option.label }}
          </SegmentedButton>
        </Segmented>
      </header>

      <div class="flex flex-col gap-2 px-5 pb-4">
        <Input
          v-model="report.form.title"
          size="md"
          :placeholder="kind.titlePlaceholder"
          :max-length="140"
          aria-label="Title"
          auto-focus
        />
        <Textarea
          v-model="report.form.description"
          size="md"
          :placeholder="kind.descriptionPlaceholder"
          :max-length="8000"
          input-class-name="min-h-28 max-h-60 overflow-y-auto"
          aria-label="Details"
        />
        <div
          v-if="report.form.error"
          class="flex items-start gap-2 rounded-control border-l-2 border-error bg-surface-cut px-3 py-2 shadow-cut"
        >
          <div class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span class="text-2xs text-muted-foreground">About this error</span>
            <span class="text-xs text-foreground">{{ report.form.error.title }}</span>
            <span
              v-if="report.form.error.detail"
              class="line-clamp-2 font-mono text-2xs break-all text-[var(--fg-subtle)]"
            >
              {{ report.form.error.detail }}
            </span>
          </div>
          <button
            type="button"
            class="grid size-6 shrink-0 place-items-center rounded-control text-[var(--fg-subtle)] hover:bg-cladd-surface-hover hover:text-foreground"
            aria-label="Leave this error out"
            @click="report.clearError()"
          >
            <X :size="13" :stroke-width="1.8" />
          </button>
        </div>
      </div>

      <section
        class="flex flex-col gap-px border-y border-border-subtle px-3 py-2"
        aria-label="Included with the report"
      >
        <div class="flex h-7 items-center justify-between px-2">
          <span class="text-2xs text-muted-foreground">Included with the report</span>
          <label
            class="flex cursor-pointer items-center gap-2 text-2xs text-muted-foreground"
            title="Tokens, passwords, cookies and your home folder are replaced before the report leaves this screen"
          >
            Hide secrets
            <Switch
              size="sm"
              :model-value="report.redact"
              aria-label="Hide secrets"
              @update:model-value="report.redact = $event === true"
            />
          </label>
        </div>
        <ReportAttachmentRow title="Versions and system" :detail="environmentLine" checked locked />
        <ReportAttachmentRow
          v-for="row in rows"
          :key="row.key"
          :title="row.title"
          :detail="row.detail"
          :checked="report.attachments[row.key]"
          :disabled="!row.available"
          @update:checked="report.setAttachment(row.key, $event)"
        />
      </section>

      <footer class="flex items-center gap-2 px-5 py-3.5">
        <p
          class="min-w-0 flex-1 text-2xs"
          :class="
            report.saveError
              ? 'line-clamp-2 break-all text-error'
              : 'truncate text-muted-foreground'
          "
          role="status"
        >
          {{ statusLine }}
        </p>
        <Button
          v-if="report.canSend"
          type="button"
          variant="transparent"
          size="sm"
          content-class-name="px-3"
          :disabled="!report.submittable"
          :loading="report.saving"
          @click="report.saveReport()"
        >
          Save as file…
        </Button>
        <Button
          v-else
          type="button"
          variant="transparent"
          size="sm"
          content-class-name="px-3"
          :disabled="!report.submittable"
          @click="report.copySummary()"
        >
          Copy summary
        </Button>
        <Button
          type="button"
          variant="solid"
          size="sm"
          content-class-name="gap-2 px-3"
          :disabled="!report.submittable"
          :loading="report.canSend ? report.sending : report.saving"
          @click="submit"
        >
          {{ report.canSend ? "Send report" : "Save report…" }}
          <KeyCaps :keys="submitKeys" quiet />
        </Button>
      </footer>
    </div>
  </Dialog>
</template>
