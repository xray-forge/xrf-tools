import { Injectable } from "@wirestate/core";
import { BoundAction, Computed } from "@wirestate/mobx";
import { LatestFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { LevelEntry } from "@xrf/ipc/types/xrf-level-source";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";

import { describeRoots } from "@/core/assets/lib/roots";
import { CommandOperation } from "@/core/operations/lib/command-operation";

/**
 * Service that lists the levels of the mounted roots for the picker.
 */
@Injectable()
export class LevelViewerListService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** All levels of the roots listed last. */
  public readonly levels: CommandOperation<Array<LevelEntry>> = new CommandOperation(this.log);

  /**
   * Listed levels that ship render geometry, so there is something to draw.
   */
  @Computed()
  public get drawable(): Array<LevelEntry> {
    return (this.levels.value ?? []).filter((entry: LevelEntry) => entry.hasGeometry);
  }

  /**
   * Clears the listing when its roots are no longer the current ones.
   */
  @BoundAction()
  public reset(): void {
    this.levels.reset();
  }

  /**
   * Lists the levels of mounted roots.
   *
   * The listing is cleared first, so a failure never offers the levels of other roots.
   *
   * @param roots - Roots to search, loose or archived.
   */
  @LatestFlow()
  public *list(roots: XrayRoots): TFlow {
    this.levels.reset();

    yield* this.levels.run({
      name: "List levels",
      subject: describeRoots(roots),
      command: () => levelsCommands.listLevels(roots),
      failure: "Could not list the levels",
    });
  }
}
