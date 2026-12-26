import { formatNumber } from "@xrf/format";
import { Nullable } from "@xrf/types";

/**
 * Formats the size of a navigation node.
 *
 * @param nodeSize - Spacing between nodes on the ground, in metres.
 * @param nodeHeight - Height of a node, in metres.
 * @returns Phrase with both sizes.
 */
export function formatNodeSize(nodeSize: Nullable<number>, nodeHeight: Nullable<number>): string {
  return `${formatNumber(nodeSize, 2)} m apart, ${formatNumber(nodeHeight, 2)} m tall`;
}
