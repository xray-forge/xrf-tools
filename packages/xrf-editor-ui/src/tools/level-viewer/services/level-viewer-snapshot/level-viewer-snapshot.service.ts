import { join } from "@tauri-apps/api/path";
import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, flowResult, RefObservable } from "@wirestate/mobx";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { systemCommands } from "@xrf/ipc/commands/system";
import { BuildInfo } from "@xrf/ipc/types/xrf-build-info";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { Logger } from "@xrf/logging";
import { getPathName } from "@xrf/path";
import { isRecord, Maybe, Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { GO_TO_LEVEL_COORDINATES_KEYBIND_COMMAND } from "@/core/level/commands";
import { ILevelCamera } from "@/core/level/lib/camera/level-camera";
import {
  formatLevelGoTo,
  isLevelGoTo,
  toLevelGoTo,
  toRoundedLevelGoTo,
} from "@/core/level/lib/camera/level-camera-goto";
import {
  ELevelConsoleProfileSource,
  ILevelConsoleProfileChoice,
  toLevelConsoleProfileChoice,
} from "@/core/level/lib/console-profile/level-console-profile-choice";
import { ILevelFeatureOptions, toLevelOutput } from "@/core/level/lib/features/level-feature-options";
import { ILevelHelperOptions, toLevelHelperOptions } from "@/core/level/lib/objects/level-helper-options";
import { ELevelWeatherSource } from "@/core/level/lib/weather/level-weather-source";
import { LevelCameraService } from "@/core/level/services/level-camera";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { LevelWeatherPlaybackService } from "@/core/level/services/level-weather-playback";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { CommandReporter } from "@/core/operations/lib/command-reporter";
import { askToOpen, askToSave } from "@/core/path/native-dialog";
import { mergeRenderFeatureOverrides } from "@/core/render/lib/settings/choice/render-feature-choice";
import { IRenderFeatureOverrides } from "@/core/render/lib/settings/choice/render-feature-overrides";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { flattenDottedRecord, unflattenDottedRecord } from "@/lib/object/dotted-record";
import { COPY_LEVEL_COORDINATES_KEYBIND_COMMAND } from "@/tools/level-viewer/commands";
import { toLevelViewerFileStem, toLevelViewerLevelName } from "@/tools/level-viewer/lib/files/level-viewer-file-stem";
import {
  compareLevelViewerSnapshot,
  ELevelViewerSnapshotStatus,
  ILevelViewerImport,
  ILevelViewerSnapshot,
  ILevelViewerSnapshotApplied,
  ILevelViewerSnapshotEntry,
  LEVEL_VIEWER_SNAPSHOT_CAMERA_DECIMALS,
  LEVEL_VIEWER_SNAPSHOT_FORMAT,
  TLevelViewerSnapshotPart,
} from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot";
import {
  LEVEL_VIEWER_SNAPSHOT_FILTERS,
  readLevelViewerSnapshot,
  writeLevelViewerSnapshot,
} from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot-files";

/**
 * Service that exports and imports level view snapshots, and copies the camera's coordinates.
 *
 * A snapshot holds the camera, the weather and what the viewer draws. File › Export view writes it whole, by default to
 * the tool's views directory. An import applies chosen values only, to the view's own settings.
 */
@Injectable()
export class LevelViewerSnapshotService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** File read for import while its dialog is open. */
  @RefObservable()
  public importing: Nullable<ILevelViewerImport> = null;

  /** Result of the import, idle before it is applied and after the dialog closes. */
  public readonly applied: CommandOperation<ILevelViewerSnapshotApplied> = new CommandOperation(this.log);

  /** Reports the exports and the reads for import. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  public constructor(
    private readonly viewService: LevelViewService = inject(LevelViewService),
    private readonly viewportService: LevelViewportService = inject(LevelViewportService),
    private readonly cameraService: LevelCameraService = inject(LevelCameraService),
    private readonly drawingService: LevelDrawingService = inject(LevelDrawingService),
    private readonly weatherPlaybackService: LevelWeatherPlaybackService = inject(LevelWeatherPlaybackService),
    private readonly weatherService: LevelWeatherService = inject(LevelWeatherService),
    private readonly consoleProfileService: LevelConsoleProfileService = inject(LevelConsoleProfileService),
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService)
  ) {}

  /**
   * Name of the open level in snapshots, an engine path with forward slashes, or null for none.
   */
  @Computed()
  public get level(): Nullable<string> {
    return toLevelViewerLevelName(this.loadService.level.value?.selected.value.source);
  }

  /**
   * Returns a snapshot of the current view with the build that draws it.
   */
  public async exportSnapshot(): Promise<ILevelViewerSnapshot> {
    return this.describe(await this.readBuild());
  }

  /**
   * Reads the build that draws the view, or null when it cannot be read.
   */
  public readBuild(): Promise<Nullable<BuildInfo>> {
    return systemCommands.getBuildInfo().catch((error: unknown) => {
      this.log.warn("Could not read the build for a level view's snapshot:", error);

      return null;
    });
  }

  /**
   * Whether the viewport has reported the camera's place, so it can be copied.
   */
  @Computed()
  public get isCameraPlaced(): boolean {
    return this.cameraService.reading !== null;
  }

  /**
   * Opens the Go to coordinates field, which accepts copied coordinates.
   */
  @KeybindCommand(GO_TO_LEVEL_COORDINATES_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerSnapshotService) => service.isCameraPlaced,
  })
  public openGoTo(): void {
    this.viewportService.openGoTo();
  }

  /**
   * Copies the camera's position in its readout's format, which Go to coordinates reads.
   */
  @KeybindCommand(COPY_LEVEL_COORDINATES_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerSnapshotService) => service.isCameraPlaced,
  })
  @LeadingFlow()
  public *copyCoordinates(): TFlow {
    const camera: Nullable<ILevelCamera> = this.cameraService.reading;

    if (!camera) {
      return;
    }

    const coordinates: string = formatLevelGoTo(toLevelGoTo(camera));

    yield* this.reporter.run({
      name: "Copy coordinates",
      subject: coordinates,
      command: () => navigator.clipboard.writeText(coordinates),
      failure: "Could not copy the coordinates",
      success: () => ({ details: coordinates, title: "Copied the coordinates" }),
    });
  }

  /**
   * Writes the current view to a file chosen in a save dialog, by default in the views directory.
   */
  @LeadingFlow()
  public *exportView(): TFlow {
    yield* this.reporter.run({
      name: "Export view",
      subject: this.level,
      command: () => this.writeView(),
      failure: "Could not export the view",
    });
  }

  /**
   * Reads a view from a file chosen in an open dialog, by default in the views directory, and compares it for import.
   */
  @LeadingFlow()
  public *beginImport(): TFlow {
    const { result } = yield* this.reporter.run({
      name: "Read view",
      command: () => this.readView(),
      failure: "Could not read the view",
    });

    if (result) {
      this.applied.reset();
      this.importing = result;
    }
  }

  /**
   * Applies the chosen entries of the file read for import.
   *
   * A call while they are being applied joins it. A failure closes the dialog and shows a notice with the reason.
   *
   * @param entries - Chosen values.
   */
  @LeadingFlow()
  public *applyImport(entries: ReadonlyArray<ILevelViewerSnapshotEntry>): TFlow {
    const importing: Nullable<ILevelViewerImport> = this.importing;

    if (!importing) {
      return;
    }

    const { error } = yield* this.applied.run({
      name: "Import view",
      subject: importing.fileName,
      command: () => this.apply(entries),
      failure: "Could not import the view",
    });

    if (error) {
      this.closeImport();
    }
  }

  @BoundAction()
  public closeImport(): void {
    this.importing = null;
    this.applied.reset();
  }

  /**
   * Returns a snapshot of the current view.
   *
   * It has the camera's place once the viewport reports it, the weather's cycle when the weather lights the level, and
   * the values of the console profile when they are custom. The settings are those of the view with every toolbar
   * toggle on, and the toggles are stored beside them.
   *
   * @param build - Build that draws the view, or null when it is not known.
   */
  public describe(build: Nullable<BuildInfo>): ILevelViewerSnapshot {
    const camera: Nullable<ILevelCamera> = this.cameraService.reading;
    const weather: LevelWeatherService = this.weatherService;
    const look: ILevelConsoleProfileChoice = this.consoleProfileService.choice;
    const features: ILevelFeatureOptions = this.viewService.features;
    const cycle: Maybe<string> = weather.source === ELevelWeatherSource.WEATHER ? weather.cycle.value?.name : null;

    return {
      format: LEVEL_VIEWER_SNAPSHOT_FORMAT,
      ...(build ? { build } : {}),
      exportedAt: new Date().toISOString(),
      level: this.level,
      camera: {
        ...(camera ? toRoundedLevelGoTo(toLevelGoTo(camera), LEVEL_VIEWER_SNAPSHOT_CAMERA_DECIMALS) : {}),
        fieldOfView: this.viewService.cameraOptions.fieldOfView,
      },
      weather: {
        ...(cycle ? { cycle } : {}),
        time: Math.round(weather.clock.report?.time ?? weather.clock.time),
        isPlaying: !weather.clock.control.isPaused,
      },
      look: {
        source: look.source,
        ...(look.source === ELevelConsoleProfileSource.CUSTOM ? { custom: look.custom } : {}),
      },
      output: toLevelOutput(
        features.output,
        this.renderSettingsService.renderResolution,
        this.renderSettingsService.renderOutputScale
      ),
      options: { ...this.viewService.options },
      helpers: { ...this.viewService.helpers },
      settings: {
        ...this.drawingService.features,
      },
    };
  }

  /**
   * Compares every value of a snapshot with the current view.
   */
  public compare(file: ILevelViewerSnapshot): Array<ILevelViewerSnapshotEntry> {
    return compareLevelViewerSnapshot(file, this.describe(null), {
      exposure: this.renderSettingsService.rendererFeatures.exposure,
      level: this.level,
    });
  }

  /**
   * Applies every change of a snapshot to the view, for the driver's import.
   *
   * @param file - Snapshot to import.
   * @returns Applied and failed values, with every compared entry.
   */
  public async importSnapshot(
    file: ILevelViewerSnapshot
  ): Promise<ILevelViewerSnapshotApplied & { entries: Array<ILevelViewerSnapshotEntry> }> {
    const entries: Array<ILevelViewerSnapshotEntry> = this.compare(file);

    return { ...(await this.apply(entries)), entries };
  }

  /**
   * Applies chosen changes of a snapshot to the view.
   *
   * Settings, output, toolbar options, helpers and console profile come first, then the weather and the camera.
   *
   * @param entries - Chosen values; those that change nothing are skipped.
   * @returns Applied values, and the failed ones with their reasons.
   */
  public async apply(entries: ReadonlyArray<ILevelViewerSnapshotEntry>): Promise<ILevelViewerSnapshotApplied> {
    const chosen: Array<ILevelViewerSnapshotEntry> = entries.filter(
      (it: ILevelViewerSnapshotEntry) => it.status === ELevelViewerSnapshotStatus.CHANGE
    );
    const {
      settings,
      output,
      options,
      helpers,
      look,
      weather,
      camera,
    }: Record<string, Maybe<TLevelViewerSnapshotPart>> = unflattenDottedRecord(
      Object.fromEntries(chosen.map((it: ILevelViewerSnapshotEntry) => [it.key, it.applied]))
    ) as Record<string, Maybe<TLevelViewerSnapshotPart>>;
    const features: ILevelFeatureOptions = this.viewService.features;

    if (settings || output) {
      this.viewService.setFeatures({
        ...(mergeRenderFeatureOverrides(
          features as IRenderFeatureOverrides,
          (settings ?? {}) as IRenderFeatureOverrides
        ) as ILevelFeatureOptions),
        output: { ...features.output, ...output },
      });
    }

    if (options) {
      this.viewService.setOptions({ ...this.viewService.options, ...options });
    }

    if (helpers) {
      // Chosen values and kinds are merged over the current helpers.
      const current: ILevelHelperOptions = this.viewService.helpers;

      this.viewService.setHelpers(
        toLevelHelperOptions({
          ...current,
          ...helpers,
          kinds: { ...current.kinds, ...(isRecord(helpers.kinds) ? helpers.kinds : {}) },
        })
      );
    }

    if (typeof look?.source === "string") {
      this.consoleProfileService.setSource(look.source as ELevelConsoleProfileSource);
    }

    if (look?.custom) {
      // Chosen values are merged over the custom console profile, or over the current one when none is custom.
      const custom: ILevelConsoleProfileChoice["custom"] = toLevelConsoleProfileChoice(
        {
          custom: unflattenDottedRecord({
            ...flattenDottedRecord(
              this.consoleProfileService.choice.custom ?? this.consoleProfileService.consoleProfile
            ),
            ...flattenDottedRecord(look.custom),
          }),
          source: ELevelConsoleProfileSource.CUSTOM,
        },
        this.renderSettingsService.rendererFeatures.exposure
      ).custom;

      if (custom) {
        this.consoleProfileService.edit(custom);
      }
    }

    const failed: ILevelViewerSnapshotApplied["failed"] = [
      ...(await this.applyWeather(weather ?? {})),
      ...this.applyCamera(camera ?? {}),
    ];
    const result: ILevelViewerSnapshotApplied = {
      applied: chosen
        .map((it: ILevelViewerSnapshotEntry) => it.key)
        .filter((key: string) => !failed.some((it: { key: string }) => it.key === key)),
      failed,
    };

    this.log.info("Imported a level view:", result);

    return result;
  }

  /**
   * Writes the current view to a file chosen in a save dialog, by default in the views directory.
   *
   * @returns Path of the written file, or null when the dialog was dismissed.
   */
  private async writeView(): Promise<Nullable<string>> {
    const snapshot: ILevelViewerSnapshot = await this.exportSnapshot();
    const directory: string = await levelsCommands.getViewDirectory();
    const start: string = await join(
      directory,
      `${toLevelViewerFileStem(this.level, new Date())}.${EXrayExtension.JSON}`
    );
    const path: Nullable<string> = await askToSave({
      filters: LEVEL_VIEWER_SNAPSHOT_FILTERS,
      start,
      title: "Export view",
    });

    return path ? writeLevelViewerSnapshot(path, snapshot) : null;
  }

  /**
   * Reads a view from a file chosen in an open dialog and compares it with the current one.
   *
   * @returns The file for import, or null when the dialog was dismissed.
   */
  private async readView(): Promise<Nullable<ILevelViewerImport>> {
    const path: Nullable<string> = await askToOpen({
      filters: LEVEL_VIEWER_SNAPSHOT_FILTERS,
      start: await levelsCommands.getViewDirectory(),
      title: "Import view",
    });

    if (!path) {
      return null;
    }

    const snapshot: ILevelViewerSnapshot = await readLevelViewerSnapshot(path);

    return { entries: this.compare(snapshot), fileName: getPathName(path), snapshot };
  }

  private async applyWeather(weather: TLevelViewerSnapshotPart): Promise<ILevelViewerSnapshotApplied["failed"]> {
    const failed: ILevelViewerSnapshotApplied["failed"] = [];

    if (typeof weather.cycle === "string") {
      await flowResult(this.weatherService.selectCycle(weather.cycle));

      if (this.weatherService.cycle.value?.name !== weather.cycle) {
        failed.push({
          key: "weather.cycle",
          reason: this.weatherService.failure ?? `the level does not play the cycle ${weather.cycle}`,
        });
      }
    }

    if (typeof weather.time === "number") {
      this.weatherPlaybackService.seek(weather.time);
    }

    if (typeof weather.isPlaying === "boolean") {
      this.weatherService.clock.setPlaying(weather.isPlaying);
    }

    return failed;
  }

  /**
   * Applies the lens, then the place, whose missing values are taken from the camera's current one.
   */
  private applyCamera({ fieldOfView, ...place }: TLevelViewerSnapshotPart): ILevelViewerSnapshotApplied["failed"] {
    if (typeof fieldOfView === "number") {
      this.viewService.setCameraOptions({ ...this.viewService.cameraOptions, fieldOfView });
    }

    if (!Object.keys(place).length) {
      return [];
    }

    const current: Nullable<ILevelCamera> = this.cameraService.reading;
    const goTo: TLevelViewerSnapshotPart = { ...(current ? toLevelGoTo(current) : {}), ...place };

    if (isLevelGoTo(goTo)) {
      this.cameraService.goTo(goTo);

      return [];
    }

    return Object.keys(place).map((key: string) => ({
      key: `camera.${key}`,
      reason: "the file places the camera only in part, and the viewport has not said where it stands",
    }));
  }
}
