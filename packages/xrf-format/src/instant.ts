import { format, isSameDay } from "date-fns";

/**
 * Formats a moment as local clock time, with its date when it falls on another day than `now`.
 *
 * @param at - Milliseconds since the Unix epoch.
 * @param now - Moment to compare the day with, in milliseconds since the Unix epoch.
 * @returns The clock time, such as `23:58:04` or `4 Mar 23:58:04`.
 */
export function formatInstant(at: number, now: number = Date.now()): string {
  return isSameDay(at, now) ? format(at, "HH:mm:ss") : format(at, "d MMM HH:mm:ss");
}
