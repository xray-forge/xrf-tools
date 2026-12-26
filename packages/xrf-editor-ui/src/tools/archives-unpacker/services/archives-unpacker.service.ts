import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { ArchiveUnpackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { ARCHIVES_JOB_UNPACK, ArchivesUnpackRequest } from "@xrf/ipc/types/xrf-editor-archives";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { describeUnpackOutcome } from "@/tools/archives-unpacker/lib/describe-unpack-outcome";

/**
 * Unpacking run of the archives unpacker, and its result.
 */
@Injectable()
export class ArchivesUnpackerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** A cancelled run keeps the files it wrote, because they cannot be told apart from files that were already there. */
  public readonly operation: JobOperation<ArchiveUnpackResult> = new JobOperation(this.log, {
    kinds: [ARCHIVES_JOB_UNPACK],
  });

  /**
   * Unpacks every archive of a directory.
   *
   * @param request - Directory of the archives, output directory, and whether existing files are replaced, which the
   *   backend refuses otherwise.
   * @returns Outcome of the run, or null when none started.
   */
  @LeadingFlow("operation")
  public *unpack(request: ArchivesUnpackRequest): TFlow<Nullable<TCommandCompletion<ArchiveUnpackResult>>> {
    const { from: source, destination } = request;

    this.log.info("Unpacking:", source, "to", destination);

    return yield* this.operation.run({
      kind: ARCHIVES_JOB_UNPACK,
      invoke: (id: string, progress) => archivesCommands.unpackDirectory(request, id, progress),
      describe: (outcome: IJobOutcome<ArchiveUnpackResult>): IJobNotice =>
        describeUnpackOutcome(source, destination, outcome),
    });
  }
}
