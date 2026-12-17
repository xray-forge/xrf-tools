import { useSessionChanges } from "@xrf/ipc/react";
import { ReactElement, ReactNode } from "react";

import { useEditSeal } from "@/core/editing";
import { KeybindsDispatcher } from "@/core/keybinds";
import { SettingsDialog } from "@/core/settings-dialog/components/SettingsDialog";
import { ToolLeaveDialog, useWindowCloseGuard } from "@/core/shell/lifecycle";

import { ApplicationShellFrame } from "./ApplicationShellFrame";
import { useRetainedSessionScopes } from "./use-retained-session-scopes";
import { useShowWhenReady } from "./use-show-when-ready";

interface IApplicationShellProps {
  children: ReactNode;
}

/**
 * Renders the shell frame, the root lifecycle service's leave prompt, settings and the keyboard dispatcher. Asks before
 * the window closes, subscribes it to committed changes, ends an undo step where a control is let go, tells the backend
 * which tools the page can open, and shows the window once this first screen is drawn.
 */
export function ApplicationShell({ children }: IApplicationShellProps): ReactElement {
  useShowWhenReady();
  useWindowCloseGuard();
  useSessionChanges();
  useEditSeal();
  useRetainedSessionScopes();

  return (
    <>
      <ApplicationShellFrame>{children}</ApplicationShellFrame>
      <ToolLeaveDialog />
      <SettingsDialog />
      <KeybindsDispatcher />
    </>
  );
}
