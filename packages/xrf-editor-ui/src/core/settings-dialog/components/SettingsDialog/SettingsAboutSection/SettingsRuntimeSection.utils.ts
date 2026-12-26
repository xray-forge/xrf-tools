import { formatBytes } from "@xrf/format";
import { MemoryUsage, RuntimeSnapshot } from "@xrf/ipc/types/xrf-editor-system";
import { Nullable } from "@xrf/types";

import { describeProcessCount, IMemoryFigures, sumWebviewMemory, toMemoryFigures } from "@/core/diagnostics/lib";

/**
 * Memory figure of the Runtime section, with a hint that qualifies it.
 */
export interface IRuntimeMemoryFigure {
  value: string;
  hint: string;
}

/**
 * Describes the backend's memory: in use and committed, as in the status bar, or resident without a reading.
 *
 * @param snapshot - Runtime snapshot, whose resident figure is the fallback.
 * @param memory - Memory reading, or `null` when the host gave none.
 * @returns The figure.
 */
export function describeBackendMemory(snapshot: RuntimeSnapshot, memory: Nullable<MemoryUsage>): IRuntimeMemoryFigure {
  if (!memory) {
    return { value: formatBytes(snapshot.process.residentMemory), hint: "resident" };
  }

  const figures: IMemoryFigures = toMemoryFigures(memory.application);

  return { value: formatBytes(figures.inUse), hint: `${formatBytes(figures.committed)} committed` };
}

/**
 * Describes the memory of all webview processes, in the same way as {@link describeBackendMemory}.
 *
 * @param snapshot - Runtime snapshot, whose descendant figure is the fallback.
 * @param memory - Memory reading, or `null` when the host gave none.
 * @returns The figure.
 */
export function describeWebviewMemory(snapshot: RuntimeSnapshot, memory: Nullable<MemoryUsage>): IRuntimeMemoryFigure {
  if (!memory?.webview.length) {
    return {
      value: formatBytes(snapshot.descendants.residentMemory),
      hint: `${describeProcessCount(snapshot.descendants.processes)}, resident`,
    };
  }

  const figures: IMemoryFigures = sumWebviewMemory(memory.webview);

  return {
    value: formatBytes(figures.inUse),
    hint: `${describeProcessCount(memory.webview.length)}, ${formatBytes(figures.committed)} committed`,
  };
}
