import { ABSENT_VALUE, formatBytes, formatBytesCompact } from "@xrf/format";
import {
  EWebviewProcessKind,
  GpuMemoryUsage,
  MemoryUsage,
  WebviewProcessKind,
  WebviewProcessMemory,
} from "@xrf/ipc/types/xrf-editor-system";
import { Nullable } from "@xrf/types";

import { IMemoryFigures, sumWebviewMemory, toMemoryFigures } from "@/core/diagnostics/lib/memory-figures";
import { IShellStatusDetail } from "@/core/shell/status-bar/shell-status-detail";
import { IShellStatusSegment } from "@/core/shell/status-bar/shell-status-segment";

/**
 * Id of the memory segment, stable across readings so its hover stays open while the figures change.
 */
const MEMORY_USAGE_SEGMENT_ID: string = "memory-usage";

/**
 * Label of each webview process kind.
 */
const WEBVIEW_PROCESS_LABELS: Record<WebviewProcessKind, string> = {
  [EWebviewProcessKind.BROWSER]: "Browser",
  [EWebviewProcessKind.RENDERER]: "Renderer",
  [EWebviewProcessKind.GPU]: "GPU",
  [EWebviewProcessKind.UTILITY]: "Utility",
  [EWebviewProcessKind.SANDBOX_HELPER]: "Sandbox helper",
  [EWebviewProcessKind.PPAPI_PLUGIN]: "Plugin",
  [EWebviewProcessKind.PPAPI_BROKER]: "Plugin broker",
  [EWebviewProcessKind.OTHER]: "Other",
};

/**
 * Summed memory of the webview processes of one kind.
 */
interface IWebviewProcessGroup {
  kind: WebviewProcessKind;
  memory: IMemoryFigures;
  processes: number;
}

/**
 * Describes a memory reading for the status bar.
 *
 * The text gives the memory in use of the backend (`B`), the webview (`W`) and the GPU (`G`), leaving out what was not
 * read. The hover adds the webview's process kinds, the renderer's video memory and budget, and the committed total of
 * the backend and the webview.
 *
 * @param usage - Reading of the backend, the webview's processes and the GPU.
 * @param details - Further hover rows, placed last.
 * @returns The segment to publish.
 */
export function describeMemoryUsage(
  usage: MemoryUsage,
  details: ReadonlyArray<IShellStatusDetail>
): IShellStatusSegment {
  const backend: IMemoryFigures = toMemoryFigures(usage.application);
  const webview: Nullable<IMemoryFigures> = usage.webview.length ? sumWebviewMemory(usage.webview) : null;
  const videoMemory: Nullable<number> = usage.gpu?.used ?? null;

  return {
    id: MEMORY_USAGE_SEGMENT_ID,
    text: [
      `B ${formatBytesCompact(backend.inUse)}`,
      webview ? `W ${formatBytesCompact(webview.inUse)}` : null,
      videoMemory === null ? null : `G ${formatBytesCompact(videoMemory)}`,
    ]
      .filter((figure: Nullable<string>): figure is string => figure !== null)
      .join(" "),
    details: [
      { label: "Backend", value: formatBytes(backend.inUse) },
      { label: "Webview", value: webview ? formatBytes(webview.inUse) : ABSENT_VALUE },
      ...groupWebviewProcesses(usage.webview).map((group: IWebviewProcessGroup): IShellStatusDetail => ({
        label: describeWebviewProcessGroup(group),
        value: formatBytes(group.memory.inUse),
        isNested: true,
      })),
      ...describeVideoMemory(usage.gpu),
      { label: "Committed", value: formatBytes(backend.committed + (webview?.committed ?? 0)) },
      ...details,
    ],
  };
}

/**
 * Lists the hover rows of video memory: the process's use, then the renderer's allocation and the budget when read.
 */
function describeVideoMemory(gpu: Nullable<GpuMemoryUsage>): Array<IShellStatusDetail> {
  if (!gpu) {
    return [{ label: "Video memory", value: ABSENT_VALUE }];
  }

  const rows: Array<IShellStatusDetail> = [
    { label: "Video memory", value: gpu.used === null ? ABSENT_VALUE : formatBytes(gpu.used) },
  ];

  if (gpu.allocated !== null) {
    rows.push({ label: "Allocated", value: formatBytes(gpu.allocated), isNested: true });
  }

  if (gpu.budget !== null) {
    rows.push({ label: "Budget", value: formatBytes(gpu.budget), isNested: true });
  }

  return rows;
}

/**
 * Sums the processes of each kind, ordered by memory in use, highest first.
 */
function groupWebviewProcesses(processes: ReadonlyArray<WebviewProcessMemory>): Array<IWebviewProcessGroup> {
  const byKind: Map<WebviewProcessKind, Array<WebviewProcessMemory>> = new Map();

  for (const process of processes) {
    const group: Array<WebviewProcessMemory> | undefined = byKind.get(process.kind);

    if (group) {
      group.push(process);
    } else {
      byKind.set(process.kind, [process]);
    }
  }

  return [...byKind.entries()]
    .map(([kind, group]: [WebviewProcessKind, Array<WebviewProcessMemory>]): IWebviewProcessGroup => ({
      kind,
      memory: sumWebviewMemory(group),
      processes: group.length,
    }))
    .sort((first: IWebviewProcessGroup, second: IWebviewProcessGroup) => second.memory.inUse - first.memory.inUse);
}

/**
 * Returns the name of a kind, with its process count when it has several, such as `Utility ×2`.
 */
function describeWebviewProcessGroup(group: IWebviewProcessGroup): string {
  const label: string = WEBVIEW_PROCESS_LABELS[group.kind];

  return group.processes > 1 ? `${label} ×${group.processes}` : label;
}
