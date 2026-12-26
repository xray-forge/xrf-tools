import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { ISessionIdentity, ISessionRevision } from "#/session/session.types";
import { SessionId } from "#/types/xrf-session";

/**
 * Returns the id of an open session, which a command needs to address it.
 *
 * @param session - Session the view holds.
 * @returns The session's id.
 *
 * @throws {XrfApplicationError} When no session is open.
 */
export function requireSessionId(session: Nullable<ISessionIdentity>): SessionId {
  if (!session) {
    throw new XrfApplicationError("No session is open");
  }

  return session.sessionId;
}

/**
 * Returns whether a change moved a session past the revision a view read.
 *
 * @param held - Session and revision the view shows.
 * @param moved - Session and revision after the change, such as a `SessionChange`.
 */
export function isSessionMovedPast(held: ISessionRevision, moved: ISessionRevision): boolean {
  return moved.sessionId === held.sessionId && moved.revision > held.revision;
}

/**
 * Returns whether an answer is older than what a view holds of the same session, so the view drops it.
 *
 * @param held - Session and revision the view shows.
 * @param answer - Session and revision of the answer, for this or another session.
 */
export function isOlderSessionAnswer(held: ISessionRevision, answer: ISessionRevision): boolean {
  return answer.sessionId === held.sessionId && answer.revision < held.revision;
}
