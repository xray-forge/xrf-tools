import { isTauri } from "@tauri-apps/api/core";
import { inject, Injectable, InjectionToken, OnDeactivation } from "@wirestate/core";
import { Logger } from "@xrf/logging";

import { sessionsCommands } from "#/commands/sessions";
import { IScopedSession } from "#/session/session.types";
import { SessionId } from "#/types/xrf-session";

/**
 * Tool a container's services hold sessions for: an application's id, or `SHELL_SESSION_TOOL`.
 */
export const SESSION_TOOL: InjectionToken<string> = new InjectionToken<string>("SessionTool");

/**
 * Tool name of the sessions the shell itself holds.
 */
export const SHELL_SESSION_TOOL = "shell" as const;

/**
 * Scope of the sessions that one tool's services hold.
 *
 * Leaving the tool deactivates its container and releases the scope: one call closes all of its sessions, and every
 * registered object is retired.
 *
 * Reloading the page releases nothing. The tool keeps its name across page loads, so the reloaded page attaches to the
 * sessions the backend still holds. The backend reads the window from the call itself.
 */
@Injectable()
export class SessionScopeService {
  public readonly log: Logger = new Logger("session-scope.service");

  private readonly sessions: Set<IScopedSession> = new Set();

  /**
   * @param tool - Tool the scope belongs to.
   */
  public constructor(public readonly tool: string = inject(SESSION_TOOL)) {}

  /**
   * Binds a session to the scope before it opens, so releasing the scope meanwhile still closes it.
   *
   * @param sessionId - Id of the session about to open.
   * @returns Resolves once the backend holds the binding.
   */
  public async bind(sessionId: SessionId): Promise<void> {
    if (isTauri()) {
      await sessionsCommands.bind(sessionId, this.tool);
    }
  }

  /**
   * Registers an object to retire when the scope is released.
   *
   * @param session - Sessions, or a follower of backend state, that a service holds for the tool.
   */
  public register(session: IScopedSession): void {
    this.sessions.add(session);
  }

  /**
   * Closes every session of the scope on the backend and retires every registered object.
   */
  @OnDeactivation()
  public release(): void {
    for (const session of this.sessions) {
      session.retire();
    }

    if (!isTauri()) {
      return;
    }

    sessionsCommands.releaseScope(this.tool).catch((error: unknown) => {
      this.log.error("Failed to release a tool's openings:", error);
    });
  }
}
