import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import { SPRITE_EQUIPMENT_JOB_PACK } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EquipmentSpritePackResult } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { describePackSpriteOutcome } from "@/core/sprite-equipment/lib";

/**
 * Service that packs equipment sheets, shared by the packer tool and the editor's repack action.
 */
@Injectable()
export class SpriteEquipmentPackerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Pack in progress. The sheet is written once at the end, so a cancelled pack leaves the output unchanged. */
  public readonly operation: JobOperation<EquipmentSpritePackResult> = new JobOperation(this.log, {
    kinds: [SPRITE_EQUIPMENT_JOB_PACK],
  });

  /**
   * Draws every declared icon into one sprite sheet, as a job that can be cancelled and holds a lease on the output.
   *
   * @param sourcePath - Directory of individual icon files.
   * @param outputPath - File the sheet is written to.
   * @param systemLtxPath - `system.ltx` that declares the icons and their cells.
   * @param isDltx - Whether to read the config with the DLTX patches of the extended engine.
   * @returns The result, or null when a pack was already running and nothing started.
   */
  @LeadingFlow("operation")
  public *packEquipmentSprite(
    sourcePath: string,
    outputPath: string,
    systemLtxPath: string,
    isDltx: boolean
  ): TFlow<Nullable<EquipmentSpritePackResult>> {
    this.log.info("Packing equipment editor:", sourcePath, outputPath, systemLtxPath);

    const completion: Nullable<TCommandCompletion<EquipmentSpritePackResult>> = yield* this.operation.run({
      kind: SPRITE_EQUIPMENT_JOB_PACK,
      invoke: (id: string, progress) =>
        spriteEquipmentCommands.packSprite({ sourcePath, outputPath, systemLtxPath, isDltx }, id, progress),
      describe: (outcome: IJobOutcome<EquipmentSpritePackResult>): IJobNotice =>
        describePackSpriteOutcome(outputPath, outcome),
    });

    if (completion?.error) {
      throw completion.error;
    }

    return completion?.result ?? null;
  }
}
