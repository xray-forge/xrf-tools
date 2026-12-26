import { Injectable } from "@wirestate/core";
import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderMemoryReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { PolledCommand } from "@/core/operations/lib/polled-command";

/**
 * Interval between memory reads, in milliseconds. Each read costs its frame a third of a millisecond.
 */
const MEMORY_POLL_INTERVAL: number = 1_000;

/**
 * GPU memory the renderer holds, with its reserve and its allocations by name.
 *
 * Frame reports leave these out, since walking every allocation slows a frame, so they are read only while a view shows
 * them. A failed read is logged and clears the value; a view then uses the frame report's totals.
 */
@Injectable()
export class RenderMemoryService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Memory report, or null before the first answer and while the renderer runs no GPU. */
  public readonly memory: PolledCommand<RenderMemoryReport> = new PolledCommand(this.log, {
    read: () =>
      renderCommands.describeMemory().catch((error: unknown): Nullable<RenderMemoryReport> => {
        this.log.warn("The renderer did not say what it holds on the GPU:", error);

        return null;
      }),
    interval: MEMORY_POLL_INTERVAL,
  });
}
