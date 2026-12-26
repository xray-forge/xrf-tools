import { Logger } from "@xrf/logging";
import { ErrorBoundary } from "@xrf/react/error-boundary";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { ApplicationProvider } from "@/ApplicationProvider";
import { ApplicationRouter } from "@/ApplicationRouter";
import { RootCrash } from "@/core/error/components/RootCrash";
import { UI_LOG } from "@/core/logging/lib/ui-log";
import { pruneAppCacheOnStart } from "@/core/settings/lib/app-cache";
import { persistIpcProfiling } from "@/core/settings/lib/ipc-profiling";
import { suppressNativeContextMenu } from "@/lib/dom/event/context-menu";

// Runs before the first backend call, so the setting applies to it.
persistIpcProfiling();

// Runs before the first log line, so the UI log file holds the whole run.
UI_LOG.install();

Logger.info("Start application");

// The page never needs the default menu back, so nothing disposes of this.
suppressNativeContextMenu();

// The call does not hold up the first paint; the backend prunes in the background, at most once a day.
pruneAppCacheOnStart();

createRoot(document.getElementById("root") as HTMLElement).render(
  <StrictMode>
    <ErrorBoundary fallback={RootCrash}>
      <ApplicationProvider>
        <ApplicationRouter />
      </ApplicationProvider>
    </ErrorBoundary>
  </StrictMode>
);
