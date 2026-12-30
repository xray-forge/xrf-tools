import { AssetRefusal } from "@xrf/ipc/types/xray-asset-pipeline";

/**
 * File that a decompile or a compile reported, with the finding and its reason.
 */
export interface IGamedataFinding {
  path: string;
  /** Finding in a word or two, such as "refused" or "orphan". */
  finding: string;
  /** Reason, or empty when the finding needs none. */
  reason: string;
}

/**
 * Creates one finding per refused file, each with its own reason.
 *
 * @param finding - Finding shared by every file.
 */
export function fromRefusals(finding: string, refusals: ReadonlyArray<AssetRefusal>): Array<IGamedataFinding> {
  return refusals.map((refusal: AssetRefusal) => ({ path: refusal.path, finding, reason: refusal.reason }));
}

/**
 * Creates one finding per path.
 *
 * @param finding - Finding shared by every path.
 * @param reason - Reason shared by every path.
 */
export function fromPaths(finding: string, reason: string, paths: ReadonlyArray<string>): Array<IGamedataFinding> {
  return paths.map((path: string) => ({ path, finding, reason }));
}
