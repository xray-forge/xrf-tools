import { useInjection } from "@wirestate/react";
import { MemoryUsage } from "@xrf/ipc/types/xrf-editor-system";
import { Nullable } from "@xrf/types";

import { RuntimeUsageService } from "@/core/diagnostics/services/runtime-usage.service";
import { usePolledCommand } from "@/core/operations/lib/use-polled-command";

/**
 * Polls the memory of the backend and the webview while the caller is mounted and the window is visible.
 *
 * @returns Latest reading, or null before the first and on a platform that has none.
 */
export function useMemoryUsage(): Nullable<MemoryUsage> {
  const runtimeUsageService: RuntimeUsageService = useInjection(RuntimeUsageService);

  return usePolledCommand(runtimeUsageService.memory);
}
