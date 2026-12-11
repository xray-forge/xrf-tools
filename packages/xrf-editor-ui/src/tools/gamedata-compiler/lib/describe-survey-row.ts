import { formatCount } from "@xrf/format";
import { GamedataSurveyRow } from "@xrf/ipc/types/xrf-asset-pipeline";

/**
 * How a kind's or a level's files stand against the last compile, in one line: how many are up to date, changed since
 * and never compiled, with what changed first.
 *
 * @param row - The row's counts.
 * @returns The row's state.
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
