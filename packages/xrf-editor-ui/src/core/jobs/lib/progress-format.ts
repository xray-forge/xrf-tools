import { formatBytes, formatCount } from "@xrf/format";
import { EProgressUnit, JobProgress, ProgressScope, ProgressUnit } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

/**
 * Number of scopes drawn as bars.
 */
export const RENDERED_PROGRESS_SCOPES: number = 2;

/**
 * Formats a count in its unit: bytes as a size, items as a grouped number.
 *
 * @param value - Count to format.
 * @param unit - Unit of the count.
 * @returns The formatted count.
 */
export function formatProgressUnits(value: number, unit: ProgressUnit): string {
  return unit === EProgressUnit.BYTES ? formatBytes(value) : formatCount(value);
}

/**
 * Formats a rate in the unit the work is counted in.
 *
 * @param rate - Units per second.
 * @param unit - Unit of the rate.
 * @returns The formatted rate, per second.
 */
export function formatProgressRate(rate: number, unit: ProgressUnit): string {
  return unit === EProgressUnit.BYTES
    ? `${formatBytes(rate)}/s`
    : `${formatProgressUnits(Math.round(rate), unit)} items/s`;
}

/**
 * Formats the counts of a scope.
 *
 * @param scope - Scope to format.
 * @returns Completed against total, or only the completed count when there is no total.
 */
export function formatProgressCounts(scope: ProgressScope): string {
  const completed: string = formatProgressUnits(scope.completed, scope.unit);

  return scope.total === null ? completed : `${completed} / ${formatProgressUnits(scope.total, scope.unit)}`;
}

/**
 * Measures how far a scope has got.
 *
 * @param scope - Scope to measure.
 * @returns Percentage from 0 to 100, or null when the total is unknown or still zero.
 */
export function toProgressPercent(scope: ProgressScope): Nullable<number> {
  if (scope.total === null || scope.total <= 0) {
    return null;
  }

  // A scope can overshoot: an unpack counts directory rows it never wrote, and a total measured first can be one off.
  return Math.min(100, (scope.completed / scope.total) * 100);
}

/**
 * Describes what a job is working on, for the line under its bars.
 *
 * Scopes too deep to draw win over the job's own `detail`, which only names the file a worker holds.
 *
 * @param progress - Snapshot to describe.
 * @returns The line, or an empty string when the bars say everything.
 */
export function describeActiveProgress(progress: Nullable<JobProgress>): string {
  if (!progress) {
    return "";
  }

  const deeper: Array<ProgressScope> = progress.scopes.slice(RENDERED_PROGRESS_SCOPES);

  if (deeper.length) {
    return deeper.map((scope: ProgressScope) => scope.id).join(" / ");
  }

  return progress.detail ?? "";
}
