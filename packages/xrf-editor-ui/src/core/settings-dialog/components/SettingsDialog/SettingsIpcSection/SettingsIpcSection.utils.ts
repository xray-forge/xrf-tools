import { IIpcCommandMetrics } from "@xrf/ipc";
import { Nullable } from "@xrf/types";

/**
 * Measure the command table is ordered by.
 */
export enum EIpcSort {
  DURATION = "duration",
  CALLS = "calls",
  RECEIVED = "received",
}

export const IPC_SORT_LABELS: Record<EIpcSort, string> = {
  [EIpcSort.DURATION]: "Time",
  [EIpcSort.CALLS]: "Calls",
  [EIpcSort.RECEIVED]: "Bytes",
};

/**
 * Sorts commands by a measure, largest first, then by name.
 *
 * @param commands - Commands to sort, in place.
 * @param sort - Measure to order by.
 * @returns The same array.
 */
export function sortIpcCommands(commands: Array<IIpcCommandMetrics>, sort: EIpcSort): Array<IIpcCommandMetrics> {
  return commands.sort((left: IIpcCommandMetrics, right: IIpcCommandMetrics) => {
    const difference: number = measureOf(right, sort) - measureOf(left, sort);

    return difference === 0 ? left.command.localeCompare(right.command) : difference;
  });
}

/**
 * Formats an average call duration, with one decimal below 10 ms.
 *
 * @param durationMs - Duration in milliseconds.
 * @returns The formatted duration.
 */
export function formatCallDuration(durationMs: number): string {
  if (durationMs >= 1000) {
    return `${(durationMs / 1000).toFixed(1)} s`;
  }

  return durationMs >= 10 ? `${Math.round(durationMs)} ms` : `${durationMs.toFixed(1)} ms`;
}

/**
 * Describes how many of a command's calls its size covers.
 *
 * @param entry - Command to describe.
 * @returns The note, or null when the size covers every call.
 */
export function describeWeighedCalls(entry: IIpcCommandMetrics): Nullable<string> {
  if (entry.weighed >= entry.calls) {
    return null;
  }

  return entry.weighed === 0 ? "not weighed" : `${entry.weighed} of ${entry.calls} weighed`;
}

/**
 * Returns the measure a command is ordered by.
 *
 * @param entry - Command to measure.
 * @param sort - Measure to return; calls include failed ones.
 */
function measureOf(entry: IIpcCommandMetrics, sort: EIpcSort): number {
  switch (sort) {
    case EIpcSort.DURATION:
      return entry.duration;
    case EIpcSort.CALLS:
      return entry.calls + entry.failures;
    case EIpcSort.RECEIVED:
      return entry.received;
  }
}
