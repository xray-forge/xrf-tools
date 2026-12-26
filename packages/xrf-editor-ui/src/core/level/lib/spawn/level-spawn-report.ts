import { Nullable } from "@xrf/types";

/**
 * Result of listing a level's spawned objects.
 */
export interface ILevelSpawnReport {
  /** Whether the listing is finished. */
  isListed: boolean;
  /** Number of level objects the spawn places. */
  objects: number;
  /** Number of distinct visuals of the drawn objects. */
  visuals: number;
  /** Reason the listing failed, which leaves no spawned object drawn, or null. */
  failure: Nullable<string>;
}

/**
 * Report of a closed level or an unfinished listing.
 */
export const EMPTY_LEVEL_SPAWN_REPORT: ILevelSpawnReport = {
  failure: null,
  isListed: false,
  objects: 0,
  visuals: 0,
};

/**
 * Returns whether the spawn's objects are still being listed.
 */
export function isLevelSpawnReading(report: ILevelSpawnReport): boolean {
  return report.failure === null && !report.isListed;
}
