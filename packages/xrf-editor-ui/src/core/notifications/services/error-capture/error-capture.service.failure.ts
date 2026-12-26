import { Nullable } from "@xrf/types";

/**
 * Failure caught by a global listener.
 */
export interface ICapturedFailure {
  /** Start of the log line: an uncaught error with its location, or an unhandled rejection. */
  what: string;
  /** Details of the notification: the location of an uncaught error, or a note that a rejection was unhandled. */
  details: string;
  /** Title of the notification, and the logged value when `cause` is null. */
  message: string;
  /** Thrown `Error`, logged with its stack, or null when something else was thrown. */
  cause: Nullable<Error>;
}
