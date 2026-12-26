import { useInjection } from "@wirestate/react";
import { SHELL_SESSION_TOOL } from "@xrf/ipc/session";
import { useMemo } from "react";

import { SettingsService } from "@/core/settings/services/settings.service";
import { useShellContribution } from "@/core/shell/contributions";
import { JOBS_PANEL } from "@/core/shell/panels/jobs/jobs-panel";
import { NOTIFICATIONS_PANEL } from "@/core/shell/panels/notifications/notification-panel";
import { IShellPanel } from "@/core/shell/panels/shell-panel";

/**
 * Publishes the shell's own panels under its key: the jobs listing in dev mode, then the notifications.
 */
export function useShellOwnPanels(): void {
  const settingsService: SettingsService = useInjection(SettingsService);
  const isDevModeEnabled: boolean = settingsService.isDevModeEnabled;

  // Left out rather than hidden, so without dev mode no mounted panel polls the backend.
  const panels: Array<IShellPanel> = useMemo(
    () => (isDevModeEnabled ? [JOBS_PANEL, NOTIFICATIONS_PANEL] : [NOTIFICATIONS_PANEL]),
    [isDevModeEnabled]
  );

  useShellContribution("panels", SHELL_SESSION_TOOL, panels);
}
