import type { App } from "vue";
import type { Router } from "vue-router";
import { recordAppError } from "./appErrors";
import { recordBreadcrumb } from "./breadcrumbs";

/**
 * Keeps Capubridge's own errors and the screens the person visits, for a problem report.
 * Errors still reach the console as before.
 */
export function installErrorCapture(app: App, router: Router) {
  app.config.errorHandler = (error, _instance, info) => {
    console.error("[vue:error]", info, error);
    recordAppError("vue", error, info);
  };

  window.addEventListener("unhandledrejection", (event) => {
    console.error("[unhandled-rejection]", event.reason);
    recordAppError("rejection", event.reason);
    event.preventDefault();
  });

  window.addEventListener("error", (event) => {
    recordAppError("window", event.error ?? event.message, event.filename || undefined);
  });

  router.afterEach((to, _from, failure) => {
    if (failure) return;
    recordBreadcrumb("screen", typeof to.name === "string" ? to.name : to.path);
  });
}
