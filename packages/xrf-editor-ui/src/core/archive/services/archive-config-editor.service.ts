import { OnDeactivation, OnProvision } from "@wirestate/core";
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

import { ARCHIVE_CONFIG_EXPORT_FILTERS, withArchiveConfigExtension } from "@/core/archive/lib/config-format";
import { ARCHIVE_DB_VOLUME_SIZE_MAX, ARCHIVE_VOLUME_FORMAT } from "@/core/archive/lib/volume-options";
import { IResolvedArchiveVolumeSize, resolveArchiveVolumeSize } from "@/core/archive/lib/volume-size";
import { EditedDocument, IEditedPart, IToolDocument, TEditKey, WrittenDocument } from "@/core/editing";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { askToSave } from "@/core/path/native-dialog";

/**
 * Fields of every archive configuration that the shared editor reads and writes.
 */
export type IArchiveEditedConfig = Pick<ArchivePackConfig, "name"> & ArchiveVolumeSettings;

/**
 * Configuration as last read, written or given as defaults, with its file.
 */
export interface IArchiveConfigSource<TConfig extends IArchiveEditedConfig> {
  readonly config: TConfig;
  /** File of the configuration, or null before one was read or written; a save then asks for a path. */
  readonly path: Nullable<string>;
}

/**
 * Options a subclass gives the editor.
 */
export interface IArchiveConfigEditorOptions<TConfig extends IArchiveEditedConfig, TSection extends string> {
  /** Job kinds that run the configuration. */
  kinds: ReadonlyArray<JobKind>;
  /** Section open at the start. */
  section: TSection;
  /** Name of the configuration in dialogs and actions, such as "packing configuration". */
  noun: string;
  /** Fields a configuration file holds. Only these are saved, undone and counted as unsaved. */
  savedKeys: ReadonlyArray<TEditKey<TConfig>>;
  /** Configuration opened when the backend's defaults cannot be read. */
  fallback: TConfig;
}

/**
 * Archive configuration editor as the shared components see it, without the tool's own fields and results.
 */
export interface IArchiveConfigEditor<TSection extends string = string> {
  readonly operation: Pick<JobOperation<unknown>, "job" | "cancel">;
  /** Configuration as the document the shell saves and undoes. */
  readonly published: IToolDocument;
  readonly config: Nullable<IArchiveEditedConfig>;
  readonly section: TSection;
  readonly noun: string;
  readonly configPath: Nullable<string>;
  readonly configName: Nullable<string>;
  readonly error: Nullable<string>;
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
 * Editor of a packing or patching configuration and its file.
 *
 * The fields a file holds form one document, so they undo and count as unsaved. The run's own fields, such as its
 * paths, are plain values beside it.
 *
 * It is a base class so that configuration I/O and the run share one `isBusy` lane, and an import cannot land over a
 * run.
 */
export abstract class ArchiveConfigEditorService<
  TConfig extends IArchiveEditedConfig,
  TResult,
  TSection extends string,
> implements IArchiveConfigEditor<TSection> {
  public readonly operation: JobOperation<TResult>;

  /** Configuration as its file holds it, with the unsaved edits. */
  public readonly document: EditedDocument<IArchiveConfigSource<TConfig>>;

  public readonly published: WrittenDocument<IArchiveConfigSource<TConfig>>;

  public readonly noun: string;

  /** Open section of the configuration. */
  @Observable()
  public section: TSection;

  /** Whether a configuration file is being read or written, or this window is starting a run. */
  @Observable()
  public isBusy: boolean = false;

  @Observable()
  protected configError: Nullable<string> = null;

  /**
   * Volumes of the configured set found in the destination at the last check.
   *
   * The confirmation shows them. The list can be out of date, but the run itself refuses to replace volumes unless
   * forced.
   */
  @Observable()
  public publishedVolumes: Array<string> = [];

  /**
   * Keys of the configured header that the volumes will not store, as of the last check. An `.xrfdb` volume stores only
   * its mount path.
   */
  @Observable()
  public unstoredHeaderKeys: Array<string> = [];

  /** Volume size as typed, in megabytes; empty uses the configured one. */
  @Observable()
  public volumeSize: string = "";

  /** Fields a file holds, with their edits. */
  private readonly fields: IEditedPart<TConfig>;

  /** Whole configuration as last set. Only the run's own fields are read from it; the saved ones come from `fields`. */
  @Observable()
  private settings: Nullable<TConfig> = null;

  private readonly savedKeys: ReadonlyArray<TEditKey<TConfig>>;

  private readonly fallback: TConfig;

  /**
   * @param log - Logger of the subclass, whose own fields are not set yet when this runs.
   * @param options - Job kinds, name, saved fields and fallback of the configuration.
   */
  protected constructor(
    public readonly log: Logger,
    options: IArchiveConfigEditorOptions<TConfig, TSection>
  ) {
    this.section = options.section;
    this.noun = options.noun;
    this.savedKeys = options.savedKeys;
    this.fallback = options.fallback;
    this.operation = new JobOperation(log, {
      kinds: options.kinds,
      // An adopted run counts as this window's own, so it clears an earlier I/O error.
      adopted: () => {
        this.configError = null;
      },
    });
    this.document = new EditedDocument(log);
    this.fields = this.document.part<TConfig>({
      read: <K extends TEditKey<TConfig>>(source: IArchiveConfigSource<TConfig>, key: K) => source.config[key],
    });
    // Undo and redo change the configuration that the result describes.
    this.fields.onReveal(() => this.resetResult());
    this.published = new WrittenDocument(this.document, {
      canWrite: () => !this.isBusy && !this.operation.isRunning,
      write: (source: IArchiveConfigSource<TConfig>) => this.save(source),
    });
  }

  /**
   * Opens the backend's defaults, or the fallback when they cannot be read, unless a configuration is already open.
   *
   * It shares a leading lane with configuration files, so neither overwrites the state of the other.
   */
  @OnProvision()
  @LeadingFlow("isBusy")
  public *load(): TFlow {
    if (this.config) {
      return;
    }

    try {
      this.open(yield* call(this.readDefaults()));
    } catch (error: unknown) {
      this.log.error(`Could not read the defaults of the ${this.noun}:`, error);

      this.open(this.fallback);
    }
  }

  /**
   * Closes the document, so a save still in progress is no longer waited for.
   */
  @OnDeactivation()
  public onDeactivation(): void {
    this.document.close();
  }

  /**
   * Edited configuration, or null before one is open.
   */
  @Computed()
  public get config(): Nullable<TConfig> {
    if (!this.settings || !this.document.source) {
      return null;
    }

    const config: TConfig = { ...this.settings };

    for (const key of this.savedKeys) {
      config[key] = this.fields.get(key);
    }

    return config;
  }

  /**
   * File last read or written, or null.
   */
  @Computed()
  public get configPath(): Nullable<string> {
    return this.document.source?.path ?? null;
  }

  /**
   * Last configuration I/O error, otherwise the error of the run.
   */
  @Computed()
  public get error(): Nullable<string> {
    return this.configError ?? this.operation.error;
  }

  /**
   * File name of the configuration, or null when it has no file.
   */
  @Computed()
  public get configName(): Nullable<string> {
    return this.configPath ? getPathName(this.configPath) : null;
  }

  /**
   * Largest volume size allowed in megabytes, zero before the defaults arrive, or null for a format without
   * an engine limit.
   */
  @Computed()
  public get maxVolumeSizeMegabytes(): Nullable<number> {
    return this.resolvedVolumeSize.maxMegabytes;
  }

  /**
   * Volume size an empty field gives in megabytes, zero before the defaults arrive, or null for an `.xrfdb`
   * set configured as one volume.
   */
  @Computed()
  public get defaultVolumeSizeMegabytes(): Nullable<number> {
    return this.resolvedVolumeSize.defaultMegabytes;
  }

  /**
   * Error of the typed volume size, or null when it is valid or empty.
   */
  @Computed()
  public get volumeSizeError(): Nullable<string> {
    return this.resolvedVolumeSize.error;
  }

  /**
   * Typed volume size in bytes when it is valid, otherwise the configured one.
   */
  @Computed()
  public get volumeSizeBytes(): Nullable<number> {
    return this.resolvedVolumeSize.bytes;
  }

  /**
   * Resolves the volume size of the run.
   *
   * The size configured for a `.db` set, or the engine's limit, is also the maximum. An `.xrfdb` set has no maximum, so
   * its configured size is only the default.
   */
  @Computed()
  private get resolvedVolumeSize(): IResolvedArchiveVolumeSize {
    const config: Nullable<TConfig> = this.config;

    if (!config) {
      return resolveArchiveVolumeSize(this.volumeSize, 0, 0);
    }

    if (ARCHIVE_VOLUME_FORMAT[config.volumeExtension] === EArchiveVolumeFormat.XRFDB) {
      return resolveArchiveVolumeSize(this.volumeSize, config.maxVolumeSize, null);
    }

    const maxBytes: number = config.maxVolumeSize ?? ARCHIVE_DB_VOLUME_SIZE_MAX;

    return resolveArchiveVolumeSize(this.volumeSize, maxBytes, maxBytes);
  }

  /**
   * Opens a configuration, dropping all edits and undo steps.
   *
   * @param config - Configuration to edit, such as the defaults or an imported one.
   * @param path - File it was read from, or null for none.
   */
  @BoundAction()
  public open(config: TConfig, path: Nullable<string> = null): void {
    this.settings = config;
    this.document.open({ config, path });
  }

  @BoundAction()
  public openSection(section: TSection): void {
    this.section = section;
  }

  /**
   * Sets the volume size of a run, without changing the configuration.
   *
   * @param volumeSize - Size in megabytes as typed, which may be empty or invalid.
   */
  @BoundAction()
  public setVolumeSize(volumeSize: string): void {
    this.volumeSize = volumeSize;
    this.resetResult();
  }

  /**
   * Clears the displayed result and the configuration error.
   */
  @BoundAction()
  public resetResult(): void {
    this.operation.reset();
    this.configError = null;
  }

  /**
   * Changes fields of the open configuration. Those a file holds become one undo step; the rest change in place.
   *
   * @param patch - Fields to change.
   */
  @BoundAction()
  public patchConfig(patch: Partial<TConfig>): void {
    if (!this.settings) {
      return;
    }

    const saved: Partial<TConfig> = {};

    for (const key of this.savedKeys) {
      if (key in patch) {
        saved[key] = patch[key];
      }
    }

    this.settings = { ...this.settings, ...patch };
    this.document.edit(`Edit the ${this.noun}`, () => this.fields.change(saved));

    // The result describes the configuration before this change.
    this.resetResult();
  }

  /**
   * Lists the volumes of the configured set already in the destination.
   *
   * It does not set `isBusy`, because it runs while the confirmation opens. A failure is logged and read as no volumes;
   * the run itself still refuses to replace any.
   *
   * @param config - Configuration with its destination set.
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
   * Lists the keys of the configured header that the volumes will not store.
   *
   * It does not set `isBusy`. A failure is logged and read as no keys; the run itself reports what it left out.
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
   * Replaces the open configuration with one read from a file, dropping its edits and undo steps.
   *
   * @param path - Configuration file to read.
   */
  @LeadingFlow("isBusy")
  public *importConfig(path: string): TFlow {
    const config: Nullable<TConfig> = this.config;

    // A save from the shell runs outside this lane, so `isBusy` is checked here too.
    if (!config || this.isBusy || this.operation.isRunning) {
      return;
    }

    const timer: Timer = new Timer();

    this.log.info("Importing config:", path);

    this.isBusy = true;
    this.configError = null;
    this.operation.clearError();

    try {
      const imported: TConfig = yield* call(this.readConfig(path, config));

      this.log.info("Config imported in:", formatDuration(timer.elapsed()));

      this.open(imported, path);
      this.operation.reset();
    } catch (error: unknown) {
      this.log.error("Import error after:", formatDuration(timer.elapsed()), error);

      this.configError = transformError(error).message;
    } finally {
      // This also runs when deactivation cancels the flow.
      this.isBusy = false;
    }
  }

  /**
   * Writes the open configuration to a file, which later saves use. Undo steps stay.
   *
   * @param path - Configuration file to write.
   */
  @LeadingFlow("isBusy")
  public *exportConfig(path: string): TFlow {
    const source: Nullable<IArchiveConfigSource<TConfig>> = this.document.source;

    if (!source || this.isBusy || this.operation.isRunning) {
      return;
    }

    this.isBusy = true;

    try {
      if (this.document.unsavedCount > 0) {
        yield* call(this.document.save({ write: (from: IArchiveConfigSource<TConfig>) => this.write(from, path) }));
      } else {
        // A document save writes nothing without edits, but an export always writes.
        const written: Nullable<IArchiveConfigSource<TConfig>> = yield* this.write(source, path);

        if (written) {
          this.document.rebase(written);
        }
      }
    } finally {
      this.isBusy = false;
    }
  }

  /**
   * Runs after a configuration file is written; does nothing unless overridden.
   */
  protected onWritten(_path: string): void {}

  /**
   * Reads the backend's defaults.
   */
  protected abstract readDefaults(): Promise<TConfig>;

  /**
   * Reads a configuration file.
   *
   * @param path - Configuration file to read.
   * @param current - Open configuration, for the fields a file does not hold.
   */
  protected abstract readConfig(path: string, current: TConfig): Promise<TConfig>;

  /**
   * Writes a configuration file.
   */
  protected abstract writeConfig(path: string, config: TConfig): Promise<unknown>;

  /**
   * Lists the volumes of the configured set already in the destination.
   */
  protected abstract listVolumes(config: TConfig): Promise<Array<string>>;

  /**
   * Saves to the file last read or written, or asks for a path when there is none.
   *
   * The editor is busy from the dialog on, so no import or export starts meanwhile.
   */
  private *save(source: IArchiveConfigSource<TConfig>): TFlow<Nullable<IArchiveConfigSource<TConfig>>> {
    this.isBusy = true;

    try {
      const path: Nullable<string> =
        source.path ?? (yield* call(askToSave({ title: `Save ${this.noun}`, filters: ARCHIVE_CONFIG_EXPORT_FILTERS })));

      return path ? yield* this.write(source, withArchiveConfigExtension(path)) : null;
    } finally {
      this.isBusy = false;
    }
  }

  /**
   * Writes the edited configuration to a file.
   *
   * @param source - Configuration and file as of the start of the write.
   * @param path - Configuration file to write.
   * @returns Configuration and file as written, or null when the write failed.
   */
  private *write(source: IArchiveConfigSource<TConfig>, path: string): TFlow<Nullable<IArchiveConfigSource<TConfig>>> {
    const config: TConfig = this.config ?? source.config;
    const timer: Timer = new Timer();

    this.log.info("Writing config:", path);

    this.configError = null;
    this.operation.clearError();

    try {
      yield* call(this.writeConfig(path, config));

      this.log.info("Config written in:", formatDuration(timer.elapsed()));
      this.onWritten(path);

      return { config, path };
    } catch (error: unknown) {
      this.log.error("Write error after:", formatDuration(timer.elapsed()), error);

      this.configError = transformError(error).message;

      return null;
    }
  }
}
