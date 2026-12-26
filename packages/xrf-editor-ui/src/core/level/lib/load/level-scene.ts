import { SessionId } from "@xrf/ipc/types/xrf-session";
import { XrayRevision } from "@xrf/ipc/types/xrf-vfs";

/**
 * Streamed scene of an open level: its session and the revision it was last streamed from scratch at.
 */
export interface ILevelScene {
  sessionId: SessionId;
  revision: XrayRevision;
}
