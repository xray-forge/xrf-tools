import { Injectable, OnProvision } from "@wirestate/core";
import { call, LeadingFlow, TFlow } from "@xrf/flow";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { ArchivePatchConfig, ArchivePatchResult } from "@xrf/ipc/types/xrf-archive-pack";
import { ARCHIVES_JOB_COMPARE, ARCHIVES_JOB_PATCH, ArchivesPatchRequest } from "@xrf/ipc/types/xrf-editor-archives";
import { JobKind } from "@xrf/ipc/types/xrf-editor-core";
import { Logger } from "@xrf/logging";

import { ArchiveConfigEditorService } from "@/core/archive/services/archive-config-editor.service";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { describePatchOutcome } from "@/tools/archives-patcher/lib/describe-patch-outcome";

/**
 * Sections of the patching configuration, in editing order.
 */
export enum EPatcherSection {
  COMPARISON = "comparison",
  OUTPUT = "output",
  SELECTION = "selection",
  HEADER = "header",
  OPTIONS = "options",
}

/**
 * Open patching configuration of the archives patcher, and its runs.
 */
@Injectable()
export class ArchivesPatcherService extends ArchiveConfigEditorService<
  ArchivePatchConfig,
  ArchivePatchResult,
  EPatcherSection
> {
  public constructor() {
    super(new Logger(__MODULE_NAME__), {
      kinds: [ARCHIVES_JOB_COMPARE, ARCHIVES_JOB_PATCH],
      section: EPatcherSection.COMPARISON,
      noun: "patching configuration",
      savedKeys: ["include", "ignore", "excludeExtensions", "header"],
    });
  }

  /**
   * Opens the backend's patching defaults, unless a configuration is already open.
   */
  @OnProvision()
  @LeadingFlow("isBusy")
  public *load(): TFlow {
    if (this.config) {
      return;
    }

    this.open(yield* call(archivesCommands.defaultPatchConfig()));
  }

  /**
   * Compares two worlds and reports the difference without writing anything.
   *
   * @param request - Worlds to compare, and the output a patch would use.
   */
  @LeadingFlow("operation")
  public *compare(request: ArchivesPatchRequest): TFlow {
    yield* this.run(ARCHIVES_JOB_COMPARE, request);
  }

  /**
   * Compares two worlds and writes the difference as a patch.
   *
   * @param request - Worlds to compare, and the output of the patch.
   */
  @LeadingFlow("operation")
  public *patch(request: ArchivesPatchRequest): TFlow {
    yield* this.run(ARCHIVES_JOB_PATCH, request);
  }

  private *run(kind: JobKind, request: ArchivesPatchRequest): TFlow {
    const config: ArchivePatchConfig = request.config;

    this.log.info(
      kind === ARCHIVES_JOB_PATCH ? "Patching:" : "Comparing:",
      config.input,
      "against",
      config.target ?? "its own loose gamedata"
    );
    this.configError = null;

    yield* this.operation.run({
      kind,
      invoke: (id: string, progress) =>
        kind === ARCHIVES_JOB_PATCH
          ? archivesCommands.patchArchives(request, id, progress)
          : archivesCommands.compareArchives(request, id, progress),
      describe: (outcome: IJobOutcome<ArchivePatchResult>): IJobNotice => describePatchOutcome(config, outcome),
    });
  }

  protected override readConfig(path: string, current: ArchivePatchConfig): Promise<ArchivePatchConfig> {
    return archivesCommands.importPatchConfig(path, current);
  }

  protected override writeConfig(path: string, config: ArchivePatchConfig): Promise<unknown> {
    return archivesCommands.exportPatchConfig(path, config);
  }

  protected override listVolumes(config: ArchivePatchConfig): Promise<Array<string>> {
    return archivesCommands.listPatchVolumes(config);
  }
}
