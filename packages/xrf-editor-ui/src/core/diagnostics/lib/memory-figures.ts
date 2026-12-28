import { WebviewProcessMemory } from "@xrf/ipc/types/xrf-editor-system";
import { ProcessMemory } from "@xrf/ipc/types/xrf-process";

/**
 * Memory held by one process, or by several summed, in bytes.
 */
export interface IMemoryFigures {
  /** Private working set, as Task Manager's Memory column shows it; the whole working set when the host lacks it. */
  inUse: number;
  /** Private commit, resident or not; GPU driver memory counts here without being in use. */
  committed: number;
}

/**
 * Converts the memory reading of one process.
 */
export function toMemoryFigures(memory: ProcessMemory): IMemoryFigures {
  return { inUse: memory.privateWorkingSet ?? memory.workingSet, committed: memory.committed };
}

/**
 * Sums the memory of the webview's processes.
 */
export function sumWebviewMemory(processes: ReadonlyArray<WebviewProcessMemory>): IMemoryFigures {
  return processes.reduce(
    (sum: IMemoryFigures, process: WebviewProcessMemory) => addMemoryFigures(sum, toMemoryFigures(process.memory)),
    { inUse: 0, committed: 0 }
  );
}

function addMemoryFigures(first: IMemoryFigures, second: IMemoryFigures): IMemoryFigures {
  return { inUse: first.inUse + second.inUse, committed: first.committed + second.committed };
}
