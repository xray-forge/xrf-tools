// Auto-generated rust bindings. Do not edit it manually.

import { XrayRevision } from "#/types/xrf-vfs";

/** A single opening, allocated by its caller before dispatch so it can also be closed while pending. */
export type SessionId = string;

/** An immutable value addressed by the opening that produced it; a held snapshot survives close. */
export type SessionSnapshot<T> = {
  sessionId: SessionId;
  /** Project revision the snapshot is current at. */
  revision: XrayRevision;
  /** Shared with later snapshots while its inputs stay current, so unrelated commits copy nothing. */
  value: T;
};
