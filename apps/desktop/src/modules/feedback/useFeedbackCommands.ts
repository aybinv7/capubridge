import { Lightbulb, MessageSquareWarning } from "lucide-vue-next";
import { useCommandProvider } from "@/composables/useCommandProvider";
import type { ReportKind } from "@/lib/diagnostics/reportRequests";

export const REPORT_BINDING = "mod+shift+h";

/** Palette entries and the shortcut that open the report dialog from anywhere. */
export function useFeedbackCommands(start: (kind: ReportKind) => void) {
  useCommandProvider("global.feedback", () => [
    {
      id: "help.report-problem",
      title: "Report a problem…",
      group: "Help" as const,
      icon: MessageSquareWarning,
      binding: REPORT_BINDING,
      global: true,
      keywords: ["bug", "issue", "feedback", "support", "broken", "error", "log", "help"],
      run: () => start("bug"),
    },
    {
      id: "help.suggest-feature",
      title: "Suggest a feature…",
      group: "Help" as const,
      icon: Lightbulb,
      keywords: ["idea", "feature", "request", "feedback", "wish"],
      run: () => start("idea"),
    },
  ]);
}
