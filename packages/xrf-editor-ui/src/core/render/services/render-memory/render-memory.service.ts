import { Injectable } from "@wirestate/core";
import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderMemoryReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { PolledCommand } from "@/core/operations/lib/polled-command";

/**
 * How often the renderer walks its GPU memory while a view shows it: each walk costs the frame it runs in a third of a
 * millisecond, so once a second, as fast as a reader follows the sections.
 */
const MEMORY_POLL_INTERVAL: number = 1_000;

/**
 * What the renderer holds on the GPU with its reserve and its allocations by name, which frame reports leave out as
 * walking every allocation costs the frame it runs in: read only while a view shows it. A failed read is logged and
 * clears the reading, so a view falls back on the frame report's totals.
 */
@Injectable()
export class RenderMemoryService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** What the renderer holds on the GPU, walked; null before the first answer and while the renderer runs no GPU. */
  public readonly memory: PolledCommand<RenderMemoryReport> = new PolledCommand(this.log, {
    read: () =>
      renderCommands.describeMemory().catch((error: unknown): Nullable<RenderMemoryReport> => {
        this.log.warn("The renderer did not say what it holds on the GPU:", error);

        return null;
      }),
    interval: MEMORY_POLL_INTERVAL,
  });
}
