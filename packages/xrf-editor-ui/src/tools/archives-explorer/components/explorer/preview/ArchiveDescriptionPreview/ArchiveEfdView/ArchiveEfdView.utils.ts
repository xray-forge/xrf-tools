import { ABSENT_VALUE, formatCount, formatNumber } from "@xrf/format";
import { ArchiveEfdDescription, ArchiveEfdPattern } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the range a function's result is trained in.
 *
 * @param description - Function to describe.
 * @returns Both ends of the range, or a placeholder when the file declares neither.
 */
export function describeResultRange(description: ArchiveEfdDescription): string {
  const { minimumResult, maximumResult } = description;

  if (minimumResult === null && maximumResult === null) {
    return ABSENT_VALUE;
  }

  return `${formatNumber(minimumResult, 3)} to ${formatNumber(maximumResult, 3)}`;
}

/**
 * Describes the inputs one term reads.
 *
 * @param pattern - Term to describe.
 * @returns Positions in the function's input list, or a phrase for a term without inputs.
 */
export function describeTermInputs(pattern: ArchiveEfdPattern): string {
  return pattern.variables.length ? `Inputs ${pattern.variables.join(", ")}` : "Reads no input";
}

/**
 * Describes the number of weights one term takes from the table.
 *
 * @param pattern - Term to describe.
 * @returns Weight count, or a phrase when the product of the input ranges is too large to compute.
 */
export function describeTermWeights(pattern: ArchiveEfdPattern): string {
  return pattern.weights === null
    ? "More weights than the ranges can be multiplied into"
    : `${formatCount(pattern.weights)} weights, the product of those inputs' ranges`;
}
