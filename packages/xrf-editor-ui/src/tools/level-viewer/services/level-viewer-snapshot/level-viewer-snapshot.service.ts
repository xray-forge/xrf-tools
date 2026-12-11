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
 * Level view snapshots: what the viewer draws, from where and under what weather, behind File › Export view (into the
 * tool's views directory by default) and Import view, and the camera's coordinates on the clipboard and back.
 *
 * A snapshot is taken whole and applied in part, a value at a time, into the view's own settings alone.
 */
@Injectable()
export class LevelViewerSnapshotService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The file read for import while its dialog is open. */
  @RefObservable()
  public importing: Nullable<ILevelViewerImport> = null;

  /** What the import applied of the file read, once it has; idle until applied, and again once the dialog closes. */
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

  /** The open level as a snapshot names it, engine paths with forward slashes; null with none open. */
  @Computed()
  public get level(): Nullable<string> {
    return toLevelViewerLevelName(this.loadService.level.value?.selected.value.source);
  }

  /**
   * @returns The view as it stands, with the build that draws it.
   */
  public async exportSnapshot(): Promise<ILevelViewerSnapshot> {
    return this.describe(await this.readBuild());
  }

  /**
   * @returns The build that draws the view, or null where it cannot be read.
   */
  public readBuild(): Promise<Nullable<BuildInfo>> {
    return systemCommands.getBuildInfo().catch((error: unknown) => {
      this.log.warn("Could not read the build for a level view's snapshot:", error);

      return null;
    });
  }

  /** Whether the viewport has said where its camera stands, so there is a place to copy. */
  @Computed()
  public get isCameraPlaced(): boolean {
    return this.cameraService.reading !== null;
  }

  /** Opens the field to go to coordinates in, which the copied coordinates paste into. */
  @KeybindCommand(GO_TO_LEVEL_COORDINATES_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerSnapshotService) => service.isCameraPlaced,
  })
  public openGoTo(): void {
    this.viewportService.openGoTo();
  }

  /** Copies the camera's position as its readout states it, which Go to coordinates reads back. */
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

  /** Writes the view as it stands where a save dialog answers, in the directory of views by default. */
  @LeadingFlow()
  public *exportView(): TFlow {
    yield* this.reporter.run({
      name: "Export view",
      subject: this.level,
      command: () => this.writeView(),
      failure: "Could not export the view",
    });
  }

  /** Reads the view an open dialog answers, from the directory of views by default, and compares it for import. */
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
   * Applies the entries chosen of the file read for import, once: a call while they are being applied joins it. One
   * that fails closes the dialog, its notice saying why.
   *
   * @param entries - The values chosen.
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
   * @param build - The build that draws the view, or null where it is not known.
   * @returns The view as it stands: the camera's place where the viewport has reported it, the weather's cycle where
   *   the weather lights the level, the look's own values where they are edited by hand, the helpers, and every setting
   *   as the view draws it with every toolbar toggle on, the toggles beside them.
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
   * @param file - A snapshot to import.
   * @returns Every value of it, compared with the view.
   */
  public compare(file: ILevelViewerSnapshot): Array<ILevelViewerSnapshotEntry> {
    return compareLevelViewerSnapshot(file, this.describe(null), {
      exposure: this.renderSettingsService.rendererFeatures.exposure,
      level: this.level,
    });
  }

  /**
   * Applies every change a snapshot makes to the view: what the driver imports.
   *
   * @param file - A snapshot to import.
   * @returns What was applied and what was not, with every value as compared.
   */
  public async importSnapshot(
    file: ILevelViewerSnapshot
  ): Promise<ILevelViewerSnapshotApplied & { entries: Array<ILevelViewerSnapshotEntry> }> {
    const entries: Array<ILevelViewerSnapshotEntry> = this.compare(file);

    return { ...(await this.apply(entries)), entries };
  }

  /**
   * Applies the changes chosen of a snapshot to the view: its settings and output, toolbar, helpers and look, then its
   * weather and camera.
   *
   * @param entries - The values chosen; those not changing the view are passed over.
   * @returns What was applied, and what could not be with why.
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
      // The values and kinds chosen over the helpers drawn now.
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
      // The values chosen over the look drawn now, which edits it by hand.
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
   * Writes the view as it stands where a save dialog answers, in the directory of views by default.
   *
   * @returns Where it was written, or null where the dialog was dismissed.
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
   * Reads the view an open dialog answers, from the directory of views by default, compared with the view.
   *
   * @returns The file for import, or null where the dialog was dismissed.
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

  /** The lens, then the place over where the camera stands now, which a file may give only in part. */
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
