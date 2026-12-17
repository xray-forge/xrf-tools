import { BoundAction, Computed, Observable } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { archivesCommands } from "@xrf/ipc/commands/archives";
import { EArchiveVolumeFormat } from "@xrf/ipc/types/xrf-archive";
import { ArchivePackConfig, ArchiveVolumeSettings } from "@xrf/ipc/types/xrf-archive-pack";
import { JobKind } from "@xrf/ipc/types/xrf-editor-core";
import { Logger, Timer } from "@xrf/logging";
import { getPathName } from "@xrf/path";
import { Nullable } from "@xrf/types";

import { ARCHIVE_DB_VOLUME_SIZE_MAX, ARCHIVE_VOLUME_FORMAT } from "@/core/archive/lib/volume-options";
import { IResolvedArchiveVolumeSize, resolveArchiveVolumeSize } from "@/core/archive/lib/volume-size";
import { JobOperation } from "@/core/jobs/lib/job-operation";

/**
 * What every archive configuration carries that the shared editor reads and writes: the volumes' name and the
 * settings both a pack and a patch write them with.
 */
export type IArchiveEditedConfig = Pick<ArchivePackConfig, "name"> & ArchiveVolumeSettings;

/**
 * Any archive configuration editor, as the shared editor components read one: blind to what its configuration holds
 * beyond the shared fields and to what its runs answer.
 */
export interface IArchiveConfigEditor<TSection extends string = string> {
  readonly operation: Pick<JobOperation<unknown>, "job" | "cancel">;
  readonly config: Nullable<IArchiveEditedConfig>;
  readonly section: TSection;
  readonly configPath: Nullable<string>;
  readonly configName: Nullable<string>;
  readonly error: Nullable<string>;
  readonly isDirty: boolean;
  readonly volumeSize: string;
  readonly volumeSizeError: Nullable<string>;
  readonly maxVolumeSizeMegabytes: Nullable<number>;
  readonly defaultVolumeSizeMegabytes: Nullable<number>;
  openSection(section: TSection): void;
  setVolumeSize(volumeSize: string): void;
  patchConfig(patch: Partial<IArchiveEditedConfig>): void;
  importConfig(path: string): TFlow;
  exportConfig(path: string): TFlow;
}

/**
 * An archive configuration being edited - packing or patching - and the file it was read from or written to.
 *
 * A base class rather than a composed part, because configuration I/O and the run share one leading `isBusy` lane
 * on the service itself: a composed editor would hold a lane of its own and let an import land over a run.
 */
export abstract class ArchiveConfigEditorService<
  TConfig extends IArchiveEditedConfig,
  TResult,
  TSection extends string,
> implements IArchiveConfigEditor<TSection> {
  public readonly operation: JobOperation<TResult>;

  @Observable()
  public config: Nullable<TConfig> = null;

  /** Which section of the configuration is open. */
  @Observable()
  public section: TSection;

  /** Set while a configuration file is being read or written, or while this window starts a run. */
  @Observable()
  public isBusy: boolean = false;

  @Observable()
  protected configError: Nullable<string> = null;

  /** Configuration file this was read from or last written to. */
  @Observable()
  public configPath: Nullable<string> = null;

  /**
   * Volumes of the configured set the destination already held when it was last looked at.
   *
   * What the confirmation shows before a run that would replace an archive the user still has. A view of the
   * filesystem at one moment rather than a guarantee: the run refuses such a destination on its own.
   */
  @Observable()
  public publishedVolumes: Array<string> = [];

  /**
   * Keys of the configured header the volumes will not hold, as the backend last answered for the configuration being
   * confirmed: an `.xrfdb` volume keeps only where it mounts.
   */
  @Observable()
  public unstoredHeaderKeys: Array<string> = [];

  /** Volume ceiling as typed, in megabytes, empty while the configured one applies. */
  @Observable()
  public volumeSize: string = "";

  /** What the configuration looked like when it was last read from or written to a file. */
  @Observable()
  private savedState: Nullable<string> = null;

  /**
   * @param log - The subclass's logger, taken here because a subclass's fields are set only after this runs.
   * @param kinds - The kinds of run the configuration is used for.
   */
  protected constructor(
    public readonly log: Logger,
    kinds: ReadonlyArray<JobKind>,
    section: TSection
  ) {
    this.section = section;
    this.operation = new JobOperation(log, {
      kinds,
      // A run this window did not await answers for the configuration as if it had: an I/O failure shown is past.
      adopted: () => {
        this.configError = null;
      },
    });
  }

  /**
   * @returns The latest configuration I/O failure, or the run's failure when configuration I/O has not failed.
   */
  @Computed()
  public get error(): Nullable<string> {
    return this.configError ?? this.operation.error;
  }

  /**
   * @returns Whether there are edits no configuration file holds.
   */
  @Computed()
  public get isDirty(): boolean {
    return Boolean(this.savedState && this.config && this.savedState !== this.toSavedState(this.config));
  }

  /**
   * @returns The file name of the open configuration, or null when nothing was imported or exported.
   */
  @Computed()
  public get configName(): Nullable<string> {
    return this.configPath ? getPathName(this.configPath) : null;
  }

  /**
   * @returns The packer's volume ceiling in megabytes, zero before defaults arrive, or null for a format no engine
   *   limit holds for.
   */
  @Computed()
  public get maxVolumeSizeMegabytes(): Nullable<number> {
    return this.resolvedVolumeSize.maxMegabytes;
  }

  /**
   * @returns The ceiling an empty field leaves in megabytes, zero before defaults arrive, or null for an `.xrfdb` set
   *   configured as one volume.
   */
  @Computed()
  public get defaultVolumeSizeMegabytes(): Nullable<number> {
    return this.resolvedVolumeSize.defaultMegabytes;
  }

  /**
   * @returns What is wrong with the typed volume size, or null when it is usable or empty.
   */
  @Computed()
  public get volumeSizeError(): Nullable<string> {
    return this.resolvedVolumeSize.error;
  }

  /**
   * @returns The typed ceiling in bytes when it is usable, and the configured one otherwise.
   */
  @Computed()
  public get volumeSizeBytes(): Nullable<number> {
    return this.resolvedVolumeSize.bytes;
  }

  /**
   * A `.db` set's configured ceiling is also the most a volume may be, the engine's own where none is configured. An
   * `.xrfdb` volume has no maximum, so its configured ceiling, or none, is only what an empty field leaves.
   */
  @Computed()
  private get resolvedVolumeSize(): IResolvedArchiveVolumeSize {
    if (!this.config) {
      return resolveArchiveVolumeSize(this.volumeSize, 0, 0);
    }

    if (ARCHIVE_VOLUME_FORMAT[this.config.volumeExtension] === EArchiveVolumeFormat.XRFDB) {
      return resolveArchiveVolumeSize(this.volumeSize, this.config.maxVolumeSize, null);
    }

    const maxBytes: number = this.config.maxVolumeSize ?? ARCHIVE_DB_VOLUME_SIZE_MAX;

    return resolveArchiveVolumeSize(this.volumeSize, maxBytes, maxBytes);
  }

  @BoundAction()
  public openSection(section: TSection): void {
    this.section = section;
  }

  /**
   * Records a per-run volume ceiling without changing the configuration's default or validation limit.
   *
   * @param volumeSize - Ceiling in megabytes as typed, which may be empty or not yet a number.
   */
  @BoundAction()
  public setVolumeSize(volumeSize: string): void {
    this.volumeSize = volumeSize;
    this.resetResult();
  }

  /**
   * Clears the displayed outcome and configuration error when an input changes.
   */
  @BoundAction()
  public resetResult(): void {
    this.operation.reset();
    this.configError = null;
  }

  /**
   * Writes fields over the open configuration.
   *
   * @param patch - Fields to change.
   */
  @BoundAction()
  public patchConfig(patch: Partial<TConfig>): void {
    if (this.config) {
      this.config = { ...this.config, ...patch };

      // A result describes the configuration that produced it and stops being true the moment one is changed.
      this.resetResult();
    }
  }

  /**
   * Looks at what the destination already holds under the configured set name.
   *
   * Its own lane rather than the form's `isBusy`: this runs while the confirmation opens, and disabling the editor
   * for a directory listing would read as the run having already started. A failure is logged and read as nothing
   * found, because the run refuses such a destination itself and a listing that did not answer is no reason to keep
   * the user from confirming.
   *
   * @param config - Configuration with the destination filled in.
   */
  @LatestFlow()
  public *checkDestination(config: TConfig): TFlow {
    try {
      this.publishedVolumes = yield* call(this.listVolumes(config));
    } catch (error: unknown) {
      this.log.error("Could not list the destination:", error);

      this.publishedVolumes = [];
    }
  }

  /**
   * Asks which keys of the configured header the volumes will not hold, for the confirmation to name.
   *
   * Its own lane, as {@link checkDestination} is. A failure is logged and read as none, because the run itself writes
   * what it can and reports what it left out.
   *
   * @param config - Configuration about to run.
   */
  @LatestFlow()
  public *checkUnstoredHeaderKeys(config: TConfig): TFlow {
    try {
      this.unstoredHeaderKeys = yield* call(archivesCommands.listUnstoredHeaderKeys(config));
    } catch (error: unknown) {
      this.log.error("Could not list the header keys left out:", error);

      this.unstoredHeaderKeys = [];
    }
  }

  /**
   * Reads a configuration file over the open configuration.
   *
   * @param path - Configuration file to read.
   */
  @LeadingFlow("isBusy")
  public *importConfig(path: string): TFlow {
    if (!this.config || this.operation.isRunning) {
      return;
    }

    const timer: Timer = new Timer();

    this.log.info("Importing config:", path);

    this.isBusy = true;
    this.configError = null;
    this.operation.clearError();

    try {
      const imported: TConfig = yield* call(this.readConfig(path, this.config));

      this.log.info("Config imported in:", formatDuration(timer.elapsed()));

      this.config = imported;
      this.configPath = path;
      this.savedState = this.toSavedState(imported);
      this.operation.reset();
    } catch (error: unknown) {
      this.log.error("Import error after:", formatDuration(timer.elapsed()), error);

      this.configError = transformError(error).message;
    } finally {
      // Deactivation also releases the form's local busy state.
      this.isBusy = false;
    }
  }

  /**
   * Writes the open configuration to a file.
   *
   * @param path - Configuration file to write.
   */
  @LeadingFlow("isBusy")
  public *exportConfig(path: string): TFlow {
    const config: Nullable<TConfig> = this.config;

    if (!config || this.operation.isRunning) {
      return;
    }

    const timer: Timer = new Timer();

    this.log.info("Exporting config:", path);

    this.isBusy = true;
    this.configError = null;
    this.operation.clearError();

    try {
      yield* call(this.writeConfig(path, config));

      this.log.info("Config exported in:", formatDuration(timer.elapsed()));

      this.configPath = path;
      this.savedState = this.toSavedState(config);
      this.onExported(path);
    } catch (error: unknown) {
      this.log.error("Export error after:", formatDuration(timer.elapsed()), error);

      this.configError = transformError(error).message;
    } finally {
      this.isBusy = false;
    }
  }

  /** Told once a configuration file was written, for a subclass that says so. */
  protected onExported(_path: string): void {}

  /** What the configuration holds that a file does, as one comparable value. */
  protected abstract toSavedState(config: TConfig): string;

  /** Reads a configuration file over what is open. */
  protected abstract readConfig(path: string, current: TConfig): Promise<TConfig>;

  /** Writes a configuration file. */
  protected abstract writeConfig(path: string, config: TConfig): Promise<unknown>;

  /** The volumes the destination already holds under the configured set name. */
  protected abstract listVolumes(config: TConfig): Promise<Array<string>>;
}
