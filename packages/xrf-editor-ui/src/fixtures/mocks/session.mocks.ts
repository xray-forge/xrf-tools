import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Nullable, Optional } from "@xrf/types";

/**
 * Arguments of a mocked session command.
 */
export type TMockSessionArgs = Record<string, unknown>;

/**
 * Value a mocked command returns, or a function that creates it from the command's arguments.
 */
export type TMockSessionValue<T, A extends TMockSessionArgs = TMockSessionArgs> = T | ((args: A) => T | Promise<T>);

/**
 * Creates a session snapshot, by default at the revision of a fresh open.
 */
export function mockSessionSnapshot<T>(
  value: T,
  sessionId: string = "fixture-session",
  revision: number = 0
): SessionSnapshot<T> {
  return { sessionId, revision, value };
}

/**
 * Answer of a mocked open: a snapshot, or null when the value is null, as for a restore that finds nothing.
 */
export type TMockSessionAnswer<T> = null extends T ? Nullable<SessionSnapshot<NonNullable<T>>> : SessionSnapshot<T>;

/**
 * Creates a mocked open command that answers under the session id it was called with.
 */
export function mockSessionResponse<T, A extends TMockSessionArgs = TMockSessionArgs>(
  response: TMockSessionValue<T, A>
): (args: A) => Promise<TMockSessionAnswer<T>> {
  return async (args: A): Promise<TMockSessionAnswer<T>> => {
    const value: T = await readMockSessionValue(response, args);

    if (value === null || value === undefined) {
      return null as TMockSessionAnswer<T>;
    }

    return mockSessionSnapshot(value, toMockSessionId(args)) as TMockSessionAnswer<T>;
  };
}

/**
 * Creates a mocked read of an open session that answers under the session id it was called with.
 *
 * A null value still gives a snapshot, unlike in {@link mockSessionResponse}.
 */
export function mockSessionRead<T, A extends TMockSessionArgs = TMockSessionArgs>(
  response: TMockSessionValue<T, A>
): (args: A) => Promise<SessionSnapshot<T>> {
  return async (args: A): Promise<SessionSnapshot<T>> =>
    mockSessionSnapshot(await readMockSessionValue(response, args), toMockSessionId(args));
}

/**
 * Reads the mocked value for a command's arguments.
 */
async function readMockSessionValue<T, A extends TMockSessionArgs>(
  response: TMockSessionValue<T, A>,
  args: A
): Promise<T> {
  return typeof response === "function" ? (response as (args: A) => T | Promise<T>)(args) : response;
}

/**
 * Finds the session id in a command's arguments or in its request object, or returns a default one.
 */
function toMockSessionId(args: TMockSessionArgs): string {
  const request = args?.request as Optional<Record<string, unknown>>;
  const id: unknown = args?.motionId ?? args?.sectorId ?? args?.sessionId ?? request?.sessionId;

  return typeof id === "string" ? id : "fixture-session";
}
