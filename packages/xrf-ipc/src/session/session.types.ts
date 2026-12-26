import { EventType } from "@wirestate/core";
import { Nullable } from "@xrf/types";

import { SessionId } from "#/types/xrf-session";
import { XrayRevision } from "#/types/xrf-vfs";

/**
 * Identity of an open session.
 */
export interface ISessionIdentity {
  sessionId: SessionId;
}

/**
 * Result of opening a session: its id, or null when the open was stopped and holds nothing.
 */
export interface ISessionOpening {
  sessionId: Nullable<SessionId>;
}

/**
 * Session and the project revision a value was read at, as every snapshot carries them.
 */
export interface ISessionRevision extends ISessionIdentity {
  revision: XrayRevision;
}

/**
 * Object that a scope's release retires: a service's sessions, or a follower of backend state such as a job operation.
 */
export interface IScopedSession {
  /**
   * Forgets every session without closing it, and stops following backend state.
   *
   * A session whose open resolves later is closed then.
   */
  retire(): void;
}

/**
 * Event that carries one session's `SessionChange` to every service.
 *
 * The service that holds the session's snapshot reads the stale parts again.
 */
export const SESSION_CHANGE_EVENT: EventType = Symbol("@/ipc/session/change");
