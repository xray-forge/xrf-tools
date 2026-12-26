import { Injectable } from "@wirestate/core";
import { systemCommands } from "@xrf/ipc/commands/system";
import { MemoryUsage, RuntimeSnapshot } from "@xrf/ipc/types/xrf-editor-system";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { PolledCommand } from "@/core/operations/lib/polled-command";

/**
 * Interval between memory reads, in milliseconds.
 */
const MEMORY_POLL_INTERVAL: number = 2_000;

/**
 * Interval between runtime snapshots, in milliseconds, so the uptime advances every second.
 */
const RUNTIME_POLL_INTERVAL: number = 1_000;

/**
 * Resource usage of the running application, read only while a view shows it.
 *
 * A failed read is logged and clears the reading.
 */
@Injectable()
export class RuntimeUsageService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Memory of the backend, the webview's processes and the GPU; null where the platform reports none. */
  public readonly memory: PolledCommand<MemoryUsage> = new PolledCommand(this.log, {
    read: () =>
      systemCommands.getMemoryUsage().catch((error: unknown): Nullable<MemoryUsage> => {
        this.log.error("Failed to read memory usage:", error);

        return null;
      }),
    interval: MEMORY_POLL_INTERVAL,
  });

  /** Session start, uptime and the machine's memory. */
  public readonly snapshot: PolledCommand<RuntimeSnapshot> = new PolledCommand(this.log, {
    read: () =>
      systemCommands.getRuntimeSnapshot().catch((error: unknown): Nullable<RuntimeSnapshot> => {
        this.log.error("Failed to read runtime snapshot:", error);

        return null;
      }),
    interval: RUNTIME_POLL_INTERVAL,
  });
}
