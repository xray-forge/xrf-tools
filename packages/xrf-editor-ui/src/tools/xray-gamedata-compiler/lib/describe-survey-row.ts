import { formatCount } from "@xrf/format";
import { GamedataSurveyRow } from "@xrf/ipc/types/xray-asset-pipeline";

/**
 * Describes the files of a kind or level since the last compile in one line.
 *
 * It counts the files that are up to date, changed and never compiled, and names the first change.
 */
export function describeSurveyRow(row: GamedataSurveyRow): string {
  const count: number = row.current + row.stale + row.unbuilt;

  if (row.stale === 0 && row.unbuilt === 0) {
    return `${formatCount(count)} file(s), up to date`;
  }

  const parts: Array<string> = [];

  if (row.unbuilt > 0) {
    parts.push(
      row.unbuilt === count
        ? `${formatCount(count)} file(s), never compiled`
        : `${formatCount(row.unbuilt)} of ${formatCount(count)} never compiled`
    );
  }

  if (row.stale > 0) {
    parts.push(`${formatCount(row.stale)} of ${formatCount(count)} changed since compiled`);
  }

  if (row.firstStale) {
    parts.push(`first: ${row.firstStale.reason}`);
  }

  return parts.join("; ");
}
