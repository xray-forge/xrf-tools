import { OnDeactivation } from "@wirestate/core";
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
 * What every archive configuration carries that the shared editor reads and writes: the volumes' name and the
 * settings both a pack and a patch write them with.
 */
export type IArchiveEditedConfig = Pick<ArchivePackConfig, "name"> & ArchiveVolumeSettings;

/** What a configuration file says: the configuration as last read, written or given as defaults, and that file. */
export interface IArchiveConfigSource<TConfig extends IArchiveEditedConfig> {
  readonly config: TConfig;
  /** Null while no file was read or written, so a save asks where to write. */
  readonly path: Nullable<string>;
}

/** What a subclass tells the editor of its configuration. */
export interface IArchiveConfigEditorOptions<TConfig extends IArchiveEditedConfig, TSection extends string> {
  /** The kinds of run the configuration is used for. */
  kinds: ReadonlyArray<JobKind>;
  /** The section open first. */
  section: TSection;
  /** What the configuration is called in dialogs and actions, such as "packing configuration". */
  noun: string;
  /** The fields a configuration file carries: only these are saved, undone and counted as unsaved. */
  savedKeys: ReadonlyArray<TEditKey<TConfig>>;
}

/**
 * Any archive configuration editor, as the shared editor components read one: blind to what its configuration holds
 * beyond the shared fields and to what its runs answer.
 */
export interface IArchiveConfigEditor<TSection extends string = string> {
  readonly operation: Pick<JobOperation<unknown>, "job" | "cancel">;
  /** The configuration as the shell saves, undoes and asks about it. */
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
 * An archive configuration being edited - packing or patching - and the file it was read from or written to. The
 * fields a file carries are a part of one document a configuration, so they undo and count as unsaved; the run's own
 * fields, such as its paths, are plain values beside it.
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

  /** The configuration as its file says it, with the edits of the fields a file carries. */
  public readonly document: EditedDocument<IArchiveConfigSource<TConfig>>;

  public readonly published: WrittenDocument<IArchiveConfigSource<TConfig>>;

  public readonly noun: string;

  /** Which section of the configuration is open. */
  @Observable()
  public section: TSection;

  /** Set while a configuration file is being read or written, or while this window starts a run. */
  @Observable()
  public isBusy: boolean = false;

  @Observable()
  protected configError: Nullable<string> = null;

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

  /** The fields a file carries, as the file says them or as edited. */
  private readonly fields: IEditedPart<TConfig>;

  /** The run's own fields, which no file carries; its saved fields are read from `fields` instead. */
  @Observable()
  private settings: Nullable<TConfig> = null;

  private readonly savedKeys: ReadonlyArray<TEditKey<TConfig>>;

  /**
   * @param log - The subclass's logger, taken here because a subclass's fields are set only after this runs.
   * @param options - What the configuration is and what of it a file carries.
   */
  protected constructor(
    public readonly log: Logger,
    options: IArchiveConfigEditorOptions<TConfig, TSection>
  ) {
    this.section = options.section;
    this.noun = options.noun;
    this.savedKeys = options.savedKeys;
    this.operation = new JobOperation(log, {
      kinds: options.kinds,
      // A run this window did not await answers for the configuration as if it had: an I/O failure shown is past.
      adopted: () => {
        this.configError = null;
      },
    });
    this.document = new EditedDocument(log);
    this.fields = this.document.part<TConfig>({
      read: <K extends TEditKey<TConfig>>(source: IArchiveConfigSource<TConfig>, key: K) => source.config[key],
    });
    // A result describes the configuration that produced it, which an undo or a redo changes too.
    this.fields.onReveal(() => this.resetResult());
    this.published = new WrittenDocument(this.document, {
      canWrite: () => !this.isBusy && !this.operation.isRunning,
      write: (source: IArchiveConfigSource<TConfig>) => this.save(source),
    });
  }

  /** Lets a save still running go, as the window it wrote for has gone. */
  @OnDeactivation()
  public onDeactivation(): void {
    this.document.close();
  }

  /**
   * @returns The configuration being edited, or null before one is open.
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
   * @returns Configuration file this was read from or last written to.
   */
  @Computed()
  public get configPath(): Nullable<string> {
    return this.document.source?.path ?? null;
  }

  /**
   * @returns The latest configuration I/O failure, or the run's failure when configuration I/O has not failed.
   */
  @Computed()
  public get error(): Nullable<string> {
    return this.configError ?? this.operation.error;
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
   * Edits a configuration, with no edits and no steps.
   *
   * @param config - The configuration, such as the defaults or what a file was read into.
   * @param path - The file it was read from, or null for none.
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
   * Writes fields over the open configuration: those a file carries as a step of the document, the rest in place.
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

    // A result describes the configuration that produced it and stops being true the moment one is changed.
    this.resetResult();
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
   * Reads a configuration file over the open configuration, letting its edits and steps go.
   *
   * @param path - Configuration file to read.
   */
  @LeadingFlow("isBusy")
  public *importConfig(path: string): TFlow {
    const config: Nullable<TConfig> = this.config;

    // A save from the shell runs outside the lane, so its busy state is read here too.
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
      // Deactivation also releases the form's local busy state.
      this.isBusy = false;
    }
  }

  /**
   * Writes the open configuration to a file, which it is then saved to. Its steps stay, as a save's do.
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
        // A save writes nothing where nothing changed, while an export writes all the same.
        const written: Nullable<IArchiveConfigSource<TConfig>> = yield* this.write(source, path);

        if (written) {
          this.document.rebase(written);
        }
      }
    } finally {
      this.isBusy = false;
    }
  }

  /** Told once a configuration file was written, for a subclass that says so. */
  protected onWritten(_path: string): void {}

  /** Reads a configuration file over what is open. */
  protected abstract readConfig(path: string, current: TConfig): Promise<TConfig>;

  /** Writes a configuration file. */
  protected abstract writeConfig(path: string, config: TConfig): Promise<unknown>;

  /** The volumes the destination already holds under the configured set name. */
  protected abstract listVolumes(config: TConfig): Promise<Array<string>>;

  /**
   * Saves to the file last read or written, asking where for a configuration no file holds yet. Busy from the dialog
   * on, so no import or export starts while it asks.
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
   * Writes the configuration as edited.
   *
   * @param source - What the file said as the write began.
   * @param path - Configuration file to write.
   * @returns What the file says now, or null where the write failed.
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
