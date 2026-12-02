import { computed, reactive, ref, shallowRef } from "vue";
import { acceptHMRUpdate, defineStore } from "pinia";
import { save } from "@tauri-apps/plugin-dialog";
import { toast } from "@/lib/toast";
import type { ReportKind, ReportRequest } from "@/lib/diagnostics/reportRequests";
import { invokeCommand, type FeedbackUploadResult } from "@/runtime/ipc";
import { reportReference, sentDescription } from "../uploadOutcome";
import { formatBytes } from "@/shared/format/numbers";
import { reportKind, type AttachmentKey } from "../reportKinds";
import {
  canSubmit,
  reportSections,
  type Attachments,
  type ReportForm,
  type ReportSnapshot,
} from "../reportModel";
import { reportFileName, reportSummary } from "../reportSummary";
import { useReportContext } from "../useReportContext";

function attachmentsFor(kind: ReportKind): Attachments {
  return { ...reportKind(kind).attachments };
}

/**
 * The report being written. The words survive closing the dialog until the report is saved,
 * so an accidental Escape loses nothing; the context is read again on every open.
 */
export const useReportStore = defineStore("feedback-report", () => {
  const context = useReportContext();
  const open = ref(false);
  const form = reactive<ReportForm>({ kind: "bug", title: "", description: "", error: null });
  const attachments = reactive<Attachments>(attachmentsFor("bug"));
  const redact = ref(true);
  const snapshot = shallowRef<ReportSnapshot | null>(null);
  const saving = ref(false);
  const sending = ref(false);
  const saveError = ref<string | null>(null);

  const submittable = computed(
    () => canSubmit(form) && snapshot.value !== null && !saving.value && !sending.value,
  );
  const canSend = computed(() => context.uploadTarget.value?.configured === true);
  const uploadHost = computed(() => context.uploadTarget.value?.host ?? null);
  const sendOffReason = computed(() => context.uploadTarget.value?.reason ?? null);

  function setKind(kind: ReportKind) {
    form.kind = kind;
    Object.assign(attachments, attachmentsFor(kind));
  }

  function setAttachment(key: AttachmentKey, on: boolean) {
    attachments[key] = on;
  }

  /** Opens the dialog for `request`, with the context as it is right now. */
  function start(request: ReportRequest) {
    if (request.kind !== form.kind) setKind(request.kind);
    if (request.error) form.error = request.error;
    saveError.value = null;
    snapshot.value = context.takeSnapshot();
    open.value = true;
    void context.loadEnvironment();
    void context.loadUploadTarget();
  }

  function clearError() {
    form.error = null;
  }

  function reset() {
    form.title = "";
    form.description = "";
    form.error = null;
    setKind("bug");
  }

  function summary(): string | null {
    if (!snapshot.value) return null;
    return reportSummary(form, context.environment.value, snapshot.value, attachments);
  }

  async function copySummary() {
    const text = summary();
    if (text === null) return;
    try {
      await navigator.clipboard.writeText(text);
      toast("Summary copied", { description: "Paste it into your message." });
    } catch (error) {
      saveError.value = `Could not copy the summary: ${String(error)}`;
    }
  }

  async function chooseDestination(taken: ReportSnapshot): Promise<string | null> {
    try {
      return await save({
        defaultPath: reportFileName(form, new Date(taken.takenAt)),
        filters: [{ name: "Capubridge report", extensions: ["zip"] }],
      });
    } catch (error) {
      saveError.value = `Could not open the save dialog: ${String(error)}`;
      return null;
    }
  }

  function announceSaved(path: string, bytes: number) {
    toast.success("Report saved", {
      description: `${formatBytes(bytes)}. Send this file with your message.`,
      duration: 10_000,
      action: {
        label: "Show in folder",
        onClick: () => {
          invokeCommand("show_in_folder", { path }).catch((error: unknown) =>
            toast.info("Could not open the folder", { description: String(error) }),
          );
        },
      },
    });
  }

  /** Asks where to save, writes the zip, and closes the dialog once it is on disk. */
  async function saveReport() {
    const taken = snapshot.value;
    const text = summary();
    if (!taken || text === null || !submittable.value) return;
    saveError.value = null;
    const path = await chooseDestination(taken);
    if (!path) return;

    saving.value = true;
    try {
      const result = await invokeCommand("feedback_save_report", {
        report: {
          path,
          summary: text,
          sections: reportSections(form, context.environment.value, taken, attachments),
          includeAppLog: attachments.appDiagnostics,
          redact: redact.value,
        },
      });
      announceSaved(result.path, result.bytes);
      reset();
      open.value = false;
    } catch (error) {
      saveError.value = String(error);
    } finally {
      saving.value = false;
    }
  }

  function announceSent(result: FeedbackUploadResult) {
    const reference = reportReference(result.sessionId);
    toast.success("Report sent", {
      description: sentDescription(result),
      duration: 10_000,
      action: {
        label: "Copy reference",
        onClick: () => {
          navigator.clipboard
            .writeText(reference)
            .catch((error: unknown) =>
              toast.info("Could not copy the reference", { description: String(error) }),
            );
        },
      },
    });
  }

  /**
   * Sends the report to the team's Capuchoo as a reported session. A failure keeps the dialog
   * open with the reason, so the person can retry or save the report as a file instead.
   */
  async function sendReport() {
    const taken = snapshot.value;
    if (!taken || !submittable.value || !canSend.value) return;
    saveError.value = null;
    sending.value = true;
    try {
      const result = await invokeCommand("feedback_upload_report", {
        report: {
          sections: reportSections(form, context.environment.value, taken, attachments),
          includeAppLog: attachments.appDiagnostics,
          redact: redact.value,
        },
      });
      announceSent(result);
      reset();
      open.value = false;
    } catch (error) {
      saveError.value = `${String(error)} You can still save it as a file.`;
    } finally {
      sending.value = false;
    }
  }

  return {
    open,
    form,
    attachments,
    redact,
    snapshot,
    saving,
    sending,
    saveError,
    submittable,
    canSend,
    uploadHost,
    sendOffReason,
    environment: context.environment,
    environmentError: context.environmentError,
    setKind,
    setAttachment,
    start,
    clearError,
    copySummary,
    saveReport,
    sendReport,
  };
});

if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useReportStore, import.meta.hot));
}
