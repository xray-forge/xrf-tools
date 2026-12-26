// Auto-generated rust bindings. Do not edit it manually.

import { XrayRevision } from "#/types/xrf-vfs";

/** Id of one opening, allocated by the caller before dispatch so a pending opening can also be closed. */
export type SessionId = string;

/** Immutable value under the id of the opening that produced it; a held snapshot survives closing the session. */
export type SessionSnapshot<T> = {
  sessionId: SessionId;
  /** Project revision the value was derived at. */
  revision: XrayRevision;
  /**
   * Value, shared with later snapshots while its inputs stay current. Specta gets it as `T`, because it cannot expand
   * a generic `Arc<T>`.
   */
  value: T;
};
