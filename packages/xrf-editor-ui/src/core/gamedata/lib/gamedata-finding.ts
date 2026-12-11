import { AssetRefusal } from "@xrf/ipc/types/xrf-asset-pipeline";

/** One file a decompile or a compile names for somebody to look at, with what it found and why. */
export interface IGamedataFinding {
  path: string;
  /** What was found, in a word or two: "refused", "orphan". */
  finding: string;
  /** Why; empty where the finding says it all. */
  reason: string;
}

/**
 * @param finding - What each of `refusals` is.
 * @param refusals - The files, each with why.
 * @returns One finding per refusal.
 */
export function fromRefusals(finding: string, refusals: ReadonlyArray<AssetRefusal>): Array<IGamedataFinding> {
  return refusals.map((refusal: AssetRefusal) => ({ path: refusal.path, finding, reason: refusal.reason }));
}

/**
 * @param finding - What each of `paths` is.
 * @param reason - Why, the same for every path.
 * @param paths - The files.
 * @returns One finding per path.
 */
export function fromPaths(finding: string, reason: string, paths: ReadonlyArray<string>): Array<IGamedataFinding> {
  return paths.map((path: string) => ({ path, finding, reason }));
}
