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
 * Root of the interface: the shell frame, the leave prompt, the settings dialog and the keyboard dispatcher.
 *
 * It also guards the window's close, follows committed session changes, ends undo steps, tells the backend which tools
 * are live, and shows the window once the first screen is drawn.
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
