import { isTauri } from "@tauri-apps/api/core";
import { Logger } from "@xrf/logging";
import { Maybe } from "@xrf/types";

import { SessionScopeService } from "#/session/session-scope.service";
import { IScopedSession, ISessionOpening } from "#/session/session.types";
import { SessionId } from "#/types/xrf-session";

/**
 * Owner of the backend sessions a service opens, including those whose frontend flow was cancelled.
 *
 * Each session is bound to its tool's scope before it opens, so the backend closes it with the tool or the window. A
 * service closes a session itself only when it ends while its tool stays open.
 */
export class Session implements IScopedSession {
  private readonly owned: Set<SessionId> = new Set();
  private readonly pending: Set<SessionId> = new Set();

  private revision: number = 0;

  /**
   * @param closeSessions - Backend command that closes the given sessions, typically a generated `close` command.
   * @param scopeService - Scope of the tool that owns the sessions.
   */
  public constructor(
    private readonly closeSessions: (sessionIds: Array<SessionId>) => Promise<unknown>,
    private readonly scopeService: SessionScopeService
  ) {
    scopeService.register(this);
  }

  /**
   * Tool that owns the sessions, which a restore passes to attach to what the tool holds.
   */
  public get tool(): string {
    return this.scopeService.tool;
  }

  /**
   * Takes ownership of a session that `open` did not allocate.
   *
   * A restore reads a session from the backend, and a settled job reports one that outlived a reload.
   *
   * @param session - Session to own, or nothing when the backend holds none.
   */
  public adopt(session: Maybe<ISessionOpening>): void {
    if (session?.sessionId) {
      this.owned.add(session.sessionId);
    }
  }

  /**
   * Opens a session under a new id and closes the sessions it replaces.
   *
   * A command that returns a null session id replaces nothing. A session closed while it opens is released once its
   * command resolves.
   *
   * @param command - Command that takes the new id first, or an adapter for a request object.
   * @param args - Remaining command arguments.
   * @returns The command's result; the caller decides whether to show it.
   */
  public async open<T extends ISessionOpening, Args extends Array<unknown>>(
    command: (sessionId: SessionId, ...args: Args) => Promise<T>,
    ...args: Args
  ): Promise<T> {
    const sessionId: SessionId = crypto.randomUUID();
    const revision: number = ++this.revision;

    let response: T;

    this.owned.add(sessionId);
    this.pending.add(sessionId);

    try {
      await this.scopeService.bind(sessionId);
      response = await command(sessionId, ...args);
    } catch (error) {
      // Only the bind and the open are guarded here, so the backend holds nothing to release.
      this.owned.delete(sessionId);

      throw error;
    } finally {
      this.pending.delete(sessionId);
    }

    if (response.sessionId === null) {
      this.owned.delete(sessionId);

      return response;
    }

    if (revision === this.revision) {
      // The backend keeps every session, so the replaced ones are closed here. Those still opening are kept, and one
      // that fails to close is retried by the next close.
      const replaced: Array<SessionId> = [...this.owned].filter((id) => id !== sessionId && !this.pending.has(id));

      if (replaced.length > 0) {
        this.closeOwned(replaced).catch((error: unknown) => {
          Logger.error("Failed to release replaced sessions:", error);
        });
      }

      return response;
    }

    // A close or a newer open came first, so this call releases the session. It stays owned, for a retry, only when
    // that fails.
    await this.closeOwned([sessionId]);

    return response;
  }

  /**
   * Closes every owned session, opened or adopted; the next call retries those that fail.
   *
   * @returns Resolves once the backend has closed them.
   */
  public async close(): Promise<void> {
    this.revision += 1;

    const ids: Array<SessionId> = [...this.owned];

    if (ids.length === 0) {
      return;
    }

    await this.closeOwned(ids);
  }

  /**
   * Closes sessions on the backend.
   *
   * They are not owned meanwhile, so another close does not send them again. If it fails they are owned again, for a
   * retry.
   */
  private async closeOwned(ids: Array<SessionId>): Promise<void> {
    for (const id of ids) {
      this.owned.delete(id);
    }

    try {
      await this.closeSessions(ids);
    } catch (error) {
      for (const id of ids) {
        this.owned.add(id);
      }

      throw error;
    }
  }

  /**
   * Forgets every owned session, since the scope's release closes them on the backend.
   *
   * A session whose open resolves later is closed then, as after `close`.
   */
  public retire(): void {
    this.revision += 1;
    this.owned.clear();
  }

  /**
   * Starts closing every owned session without waiting, for a synchronous teardown.
   *
   * A failure is logged, and the next `close` retries it. Outside the desktop shell it does nothing.
   */
  public release(): void {
    if (!isTauri()) {
      return;
    }

    this.close().catch((error: unknown) => {
      Logger.error("Failed to release a session on deactivation:", error);
    });
  }
}
