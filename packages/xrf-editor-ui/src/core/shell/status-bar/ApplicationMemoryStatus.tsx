import { Nullable } from "@xrf/types";
import { ReactElement } from "react";

import { ApplicationStatusSegment } from "@/core/shell/status-bar/ApplicationStatusSegment";
import { readPageScriptHeapDetail, TMemoryDetailSource } from "@/core/shell/status-bar/memory-detail-source";
import { IShellStatusSegment } from "@/core/shell/status-bar/shell-status-segment";
import { useMemoryUsageSegment } from "@/core/shell/status-bar/use-memory-usage-segment";

const SOURCES: ReadonlyArray<TMemoryDetailSource> = [readPageScriptHeapDetail];

/**
 * Memory use of the backend, the webview and the GPU, with the page's script heap in its hover.
 */
export function ApplicationMemoryStatus(): ReactElement {
  const segment: Nullable<IShellStatusSegment> = useMemoryUsageSegment(SOURCES);

  // JSX in both branches, since the automatic `observer` wrapping needs it and `null` breaks reactivity.
  return segment ? <ApplicationStatusSegment segment={segment} /> : <></>;
}
