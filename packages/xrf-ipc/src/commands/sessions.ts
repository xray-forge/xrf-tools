// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { SessionId } from "#/types/xrf-session";

/** The wire name of every command of the `sessions` plugin. */
export enum ESessionsCommand {
  BIND = "plugin:sessions|bind",
  RELEASE_SCOPE = "plugin:sessions|release_scope",
  RETAIN_SCOPES = "plugin:sessions|retain_scopes",
}

/** Commands */
export const sessionsCommands = {
  /**
   * Binds a session id to a tool of the invoking window, so the session closes with the tool. Bind it before opening it,
   * because an unbound id is refused.
   */
  bind: (sessionId: SessionId, tool: string) => __TAURI_INVOKE<void>(ESessionsCommand.BIND, { sessionId, tool }),
  /**
   * Closes every session a tool of the invoking window holds, in every domain, and returns their number.
   *
   * The command is synchronous, so it runs in the order the page sent its calls: a session bound after it, by the tool
   * opened again, stays open.
   */
  releaseScope: (tool: string) => __TAURI_INVOKE<number>(ESessionsCommand.RELEASE_SCOPE, { tool }),
  /**
   * Closes every session of the invoking window that none of `tools` holds, and returns their number.
   *
   * A page calls it as it starts, because a reloaded page could not release the sessions it left. The command is
   * synchronous, so it runs in the order the page sent its calls.
   */
  retainScopes: (tools: Array<string>) => __TAURI_INVOKE<number>(ESessionsCommand.RETAIN_SCOPES, { tools }),
};

/** What each command of the `sessions` plugin takes and resolves to, keyed by its wire name. */
export interface ISessionsCommandSignatures {
  [ESessionsCommand.BIND]: IIpcCommandSignature<typeof sessionsCommands.bind, ["sessionId", "tool"]>;
  [ESessionsCommand.RELEASE_SCOPE]: IIpcCommandSignature<typeof sessionsCommands.releaseScope, ["tool"]>;
  [ESessionsCommand.RETAIN_SCOPES]: IIpcCommandSignature<typeof sessionsCommands.retainScopes, ["tools"]>;
}
