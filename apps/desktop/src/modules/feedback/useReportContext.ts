import { shallowRef } from "vue";
import router from "@/router";
import { appErrorSnapshot } from "@/lib/diagnostics/appErrors";
import { breadcrumbSnapshot } from "@/lib/diagnostics/breadcrumbs";
import { invokeCommand, type FeedbackEnvironment, type FeedbackUploadTarget } from "@/runtime/ipc";
import { useConsoleStore } from "@/stores/console.store";
import { useDevicesStore } from "@/stores/devices.store";
import { useTargetsStore } from "@/stores/targets.store";
import { useNetworkSnapshot } from "@/composables/useNetworkSnapshot";
import type { ReportSnapshot } from "./reportModel";
import { consoleSection, deviceFacts, failedRequestsSection } from "./reportSections";

/**
 * Reads what a report can carry. The snapshot is taken when the dialog opens, so the report
 * describes the moment of the problem and later traffic does not re-render the dialog.
 */
export function useReportContext() {
  const consoleStore = useConsoleStore();
  const devices = useDevicesStore();
  const targets = useTargetsStore();
  const network = useNetworkSnapshot();

  const environment = shallowRef<FeedbackEnvironment | null>(null);
  const environmentError = shallowRef<string | null>(null);
  let environmentRequest: Promise<void> | null = null;

  const uploadTarget = shallowRef<FeedbackUploadTarget | null>(null);

  function loadEnvironment(): Promise<void> {
    environmentRequest ??= invokeCommand("feedback_environment")
      .then((facts) => {
        environment.value = facts;
        environmentError.value = null;
      })
      .catch((error: unknown) => {
        environmentError.value = String(error);
        environmentRequest = null;
      });
    return environmentRequest;
  }

  /** Whether sending is on, asked on every open so a fixed setting shows without a reload. */
  async function loadUploadTarget(): Promise<void> {
    try {
      uploadTarget.value = await invokeCommand("feedback_upload_target");
    } catch (error) {
      uploadTarget.value = {
        configured: false,
        host: null,
        reason: `this build cannot send reports (${String(error)})`,
      };
    }
  }

  function takeSnapshot(): ReportSnapshot {
    const target = targets.selectedTarget;
    const route = router.currentRoute.value;
    return {
      takenAt: Date.now(),
      screen: {
        name: typeof route.name === "string" ? route.name : route.path,
        path: route.path,
      },
      device: deviceFacts(devices.selectedDevice ?? null, target),
      appErrors: appErrorSnapshot(),
      steps: breadcrumbSnapshot(),
      console: target ? consoleSection(consoleStore.entries, consoleStore.exceptions) : null,
      failedRequests: failedRequestsSection(network.entries()),
    };
  }

  return {
    environment,
    environmentError,
    uploadTarget,
    loadEnvironment,
    loadUploadTarget,
    takeSnapshot,
  };
}
