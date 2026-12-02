<script setup lang="ts">
import { onUnmounted } from "vue";
import { listenForReports } from "@/lib/diagnostics/reportRequests";
import ReportDialog from "./ReportDialog.vue";
import { useReportStore } from "./stores/useReportStore";
import { useFeedbackCommands } from "./useFeedbackCommands";

const report = useReportStore();

useFeedbackCommands((kind) => report.start({ kind }));
onUnmounted(listenForReports((request) => report.start(request)));
</script>

<template>
  <ReportDialog />
</template>
