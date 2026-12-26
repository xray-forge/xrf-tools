import { isTauri } from "@tauri-apps/api/core";
import { sessionsCommands } from "@xrf/ipc/commands/sessions";
import { SHELL_SESSION_TOOL } from "@xrf/ipc/session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";
import { useEffect, useRef } from "react";

import { useCurrentTool } from "@/core/routing/current-tool.context";
import { IToolDescriptor } from "@/core/routing/tool";

const log: Logger = new Logger(__MODULE_NAME__);

/**
 * Tells the backend once, as the page starts, which tools of the window are live: the shell and the tool the page opens
 * on.
 *
 * A page reload runs no teardown, so the backend closes what any other tool of the previous page still held.
 */
export function useRetainedSessionScopes(): void {
  const tool: Nullable<IToolDescriptor> = useCurrentTool();
  const isRetained = useRef<boolean>(false);

  useEffect(() => {
    if (isRetained.current || !isTauri()) {
      return;
    }

    isRetained.current = true;

    const live: Array<string> = [SHELL_SESSION_TOOL, ...(tool ? [tool.id] : [])];

    sessionsCommands.retainScopes(live).catch((error: unknown) => {
      log.error("Failed to release what the window's previous page held:", error);
    });
  }, [tool]);
}
