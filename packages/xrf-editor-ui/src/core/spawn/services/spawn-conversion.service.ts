import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { spawnCommands } from "@xrf/ipc/commands/spawn";
import {
  ESpawnConversion,
  SPAWN_JOB_PACK,
  SPAWN_JOB_UNPACK,
  SpawnConversionResult,
  SpawnConvertRequest,
} from "@xrf/ipc/types/xrf-editor-spawn";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { JobOperation } from "@/core/jobs/lib/job-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { describeSpawnConversionOutcome } from "@/core/spawn/lib/describe-spawn-conversion-outcome";

/**
 * Runner of spawn conversions, one at a time, as jobs that the root jobs service lists.
 */
@Injectable()
export class SpawnConversionService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly operation: JobOperation<SpawnConversionResult> = new JobOperation(this.log, {
    kinds: [SPAWN_JOB_PACK, SPAWN_JOB_UNPACK],
  });

  /**
   * Packs a directory of chunks into a spawn file, unless a conversion is already running.
   *
   * @param request - Chunk directory, spawn file to write, and whether an existing file may be replaced.
   * @returns How the run ended, or null when none started.
   */
  @LeadingFlow("operation")
  public *pack(request: SpawnConvertRequest): TFlow<Nullable<TCommandCompletion<SpawnConversionResult>>> {
    const { source, destination } = request;

    this.log.info("Packing spawn:", source, "to", destination);

    return yield* this.operation.run({
      kind: SPAWN_JOB_PACK,
      invoke: (id, progress) => spawnCommands.packFile(request, id, progress),
      describe: (outcome) => describeSpawnConversionOutcome(ESpawnConversion.PACK, source, destination, outcome),
    });
  }

  /**
   * Unpacks a spawn file into a directory, unless a conversion is already running.
   *
   * @param request - Spawn file, directory to write, and whether an existing directory may be replaced.
   * @returns How the run ended, or null when none started.
   */
  @LeadingFlow("operation")
  public *unpack(request: SpawnConvertRequest): TFlow<Nullable<TCommandCompletion<SpawnConversionResult>>> {
    const { source, destination } = request;

    this.log.info("Unpacking spawn:", source, "to", destination);

    return yield* this.operation.run({
      kind: SPAWN_JOB_UNPACK,
      invoke: (id, progress) => spawnCommands.unpackFile(request, id, progress),
      describe: (outcome) => describeSpawnConversionOutcome(ESpawnConversion.UNPACK, source, destination, outcome),
    });
  }
}
