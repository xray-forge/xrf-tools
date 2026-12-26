import { formatCount } from "@xrf/format";
import { Nullable } from "@xrf/types";

/**
 * Day in milliseconds.
 */
const DAY_MS: number = 24 * 60 * 60 * 1000;

/**
 * Formats how long ago files were last used, in whole days.
 *
 * @param lastUsed - Time of the last write or cache read, in milliseconds since the epoch, or null when there are none.
 * @param now - Current time, in milliseconds since the epoch.
 * @returns Text such as `used 3 days ago`, or an empty string for null.
 */
export function describeLastUse(lastUsed: Nullable<number>, now: number): string {
  if (lastUsed === null) {
    return "";
  }

  const days: number = Math.floor(Math.max(0, now - lastUsed) / DAY_MS);

  return days === 0 ? "used today" : days === 1 ? "used yesterday" : `used ${formatCount(days)} days ago`;
}
