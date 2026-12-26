import { formatBytes } from "@xrf/format";
import { Nullable } from "@xrf/types";

import { IPageScriptHeap, readPageScriptHeap } from "@/core/diagnostics/lib/page-script-heap";
import { IShellStatusDetail } from "@/core/shell/status-bar/shell-status-detail";

/**
 * Source of a further row in the memory hover, called on every memory reading.
 *
 * @returns The row, or `null` when the source has nothing to show.
 */
export type TMemoryDetailSource = () => Nullable<IShellStatusDetail>;

/**
 * Reads the page's script heap and its limit as a memory hover row.
 *
 * @returns The row, or `null` on an engine that publishes no heap figures.
 */
export function readPageScriptHeapDetail(): Nullable<IShellStatusDetail> {
  const heap: Nullable<IPageScriptHeap> = readPageScriptHeap();

  return heap ? { label: "Script heap", value: `${formatBytes(heap.used)} / ${formatBytes(heap.limit)}` } : null;
}
