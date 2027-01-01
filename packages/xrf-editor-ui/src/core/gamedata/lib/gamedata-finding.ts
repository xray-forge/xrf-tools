import { AssetFinding } from "@xrf/ipc/types/xray-asset-pipeline";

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
 * Creates one finding per reported file, each with its own reason.
 *
 * @param finding - Finding shared by every file.
 */
export function fromAssetFindings(finding: string, reported: ReadonlyArray<AssetFinding>): Array<IGamedataFinding> {
  return reported.map(({ path, reason }: AssetFinding) => ({ path, finding, reason }));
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
