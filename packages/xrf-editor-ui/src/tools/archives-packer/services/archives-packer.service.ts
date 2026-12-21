import { EventBus, inject, Injectable, OnProvision } from "@wirestate/core";
import { flowResult } from "@wirestate/mobx";
import { call, LeadingFlow, TFlow } from "@xrf/flow";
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

/** Sections of the packing configuration, in the order they are edited. */
export enum EPackerSection {
  OUTPUT = "output",
  SELECTION = "selection",
  HEADER = "header",
  OPTIONS = "options",
}

/**
 * The packing configuration being edited, and what was done with it.
 *
 * A service rather than editor state because the shell draws the section navigation outside this
 * tool's tree, and because import, export and what counts as unsaved are worth testing without a
 * rendered editor around them.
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
    });
  }

  /**
   * Opens the editor on the packer's own defaults.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.restore());
  }

  /**
   * Reads the packing defaults the backend reports.
   *
   * Defaults, configuration I/O and packing share a leading lane so they cannot overwrite each other's state.
   */
  @LeadingFlow("isBusy")
  private *restore(): TFlow {
    try {
      this.open(yield* call(archivesCommands.defaultPackConfig()));
    } catch (error: unknown) {
      this.log.error("Could not read packing defaults:", error);

      this.open(FALLBACK_PACK_CONFIG);
    }
  }

  /**
   * Packs a resolved configuration.
   *
   * Takes the configuration to pack rather than reading its own, because the paths come from the
   * editor's pickers and never belong to the configuration itself.
   *
   * @param config - Configuration with the source and destination filled in.
   * @param isForced - Whether the user agreed to replace volumes the destination already holds.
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
      // Releasing this view unlocks the form; the job continues through JobsService.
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
