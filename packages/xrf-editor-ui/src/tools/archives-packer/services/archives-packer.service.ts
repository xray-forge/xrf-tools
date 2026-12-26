import { EventBus, inject, Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { ArchivePackConfig, ArchivePackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { ARCHIVES_JOB_PACK } from "@xrf/ipc/types/xrf-editor-archives";
import { Logger } from "@xrf/logging";

import { ArchiveConfigEditorService } from "@/core/archive/services/archive-config-editor.service";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { emitNotification, ENotificationSeverity } from "@/core/notifications/lib";
import { EToolId } from "@/core/routing/tool";
import { describePackOutcome } from "@/tools/archives-packer/lib/describe-pack-outcome";
import { FALLBACK_PACK_CONFIG } from "@/tools/archives-packer/lib/pack-config";

/**
 * Sections of the packing configuration, in editing order.
 */
export enum EPackerSection {
  OUTPUT = "output",
  SELECTION = "selection",
  HEADER = "header",
  OPTIONS = "options",
}

/**
 * Open packing configuration of the archives packer, and its runs.
 */
@Injectable()
export class ArchivesPackerService extends ArchiveConfigEditorService<
  ArchivePackConfig,
  ArchivePackResult,
  EPackerSection
> {
  public constructor(private readonly eventBus: EventBus = inject(EventBus)) {
    super(new Logger(__MODULE_NAME__), {
      kinds: [ARCHIVES_JOB_PACK],
      section: EPackerSection.OUTPUT,
      noun: "packing configuration",
      savedKeys: ["includeDirectories", "includeFiles", "excludeDirectories", "excludeExtensions", "header"],
      fallback: FALLBACK_PACK_CONFIG,
    });
  }

  /**
   * Packs a configuration.
   *
   * @param config - Configuration with the source and output paths filled in, which the open one does not hold.
   * @param isForced - Whether volumes already in the output are replaced.
   */
  @LeadingFlow("isBusy")
  public *pack(config: ArchivePackConfig, isForced: boolean): TFlow {
    this.log.info("Packing:", config.source);

    this.isBusy = true;
    this.configError = null;

    try {
      yield* this.operation.run({
        kind: ARCHIVES_JOB_PACK,
        invoke: (id: string, progress) => archivesCommands.packDirectory({ config, isForced }, id, progress),
        describe: (outcome: IJobOutcome<ArchivePackResult>): IJobNotice => describePackOutcome(config, outcome),
      });
    } finally {
      // This unlocks the form; the job goes on in `JobsService`.
      this.isBusy = false;
    }
  }

  protected override onWritten(path: string): void {
    emitNotification(this.eventBus, {
      details: path,
      severity: ENotificationSeverity.SUCCESS,
      source: EToolId.ARCHIVES_PACKER,
      title: "Saved packing configuration",
    });
  }

  protected override readDefaults(): Promise<ArchivePackConfig> {
    return archivesCommands.defaultPackConfig();
  }

  protected override readConfig(path: string, current: ArchivePackConfig): Promise<ArchivePackConfig> {
    return archivesCommands.importPackConfig(path, current);
  }

  protected override writeConfig(path: string, config: ArchivePackConfig): Promise<unknown> {
    return archivesCommands.exportPackConfig(path, config);
  }

  protected override listVolumes(config: ArchivePackConfig): Promise<Array<string>> {
    return archivesCommands.listPackVolumes(config);
  }
}
