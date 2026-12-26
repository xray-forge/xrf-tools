import { MemoryUsage } from "@xrf/ipc/types/xrf-editor-system";
import { Nullable } from "@xrf/types";
import { useMemo } from "react";

import { useMemoryUsage } from "@/core/diagnostics/lib/use-memory-usage";
import { TMemoryDetailSource } from "@/core/shell/status-bar/memory-detail-source";
import { describeMemoryUsage } from "@/core/shell/status-bar/memory-usage-segment";
import { IShellStatusDetail } from "@/core/shell/status-bar/shell-status-detail";
import { IShellStatusSegment } from "@/core/shell/status-bar/shell-status-segment";

/**
 * Polls memory use into a status bar segment.
 *
 * @param sources - Sources of further hover rows, in order; keep the list stable, since a new one rebuilds the segment.
 * @returns The segment, or `null` before the first reading and on a platform that gives none.
 */
export function useMemoryUsageSegment(sources: ReadonlyArray<TMemoryDetailSource>): Nullable<IShellStatusSegment> {
  const usage: Nullable<MemoryUsage> = useMemoryUsage();

  return useMemo(
    () =>
      usage
        ? describeMemoryUsage(
            usage,
            sources
              .map((source: TMemoryDetailSource) => source())
              .filter((detail: Nullable<IShellStatusDetail>): detail is IShellStatusDetail => detail !== null)
          )
        : null,
    [usage, sources]
  );
}
