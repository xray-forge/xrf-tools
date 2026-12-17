import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, flowResult, RefObservable, runInAction } from "@wirestate/mobx";
import { transformError, XrfApplicationError } from "@xrf/errors";
import { call, LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { LEVELS_JOB_CAPTURE_MAP } from "@xrf/ipc/types/xrf-editor-levels";
import { CaptureOutcome } from "@xrf/ipc/types/xrf-editor-render";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LevelMapDescription, SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { ILevelSavedWeather } from "@/core/level/lib/weather/level-saved-weather";
import { LEVEL_WEATHER_NOON } from "@/core/level/lib/weather/level-weather-control";
import { LevelCameraService } from "@/core/level/services/level-camera";
import { LevelCapturesService } from "@/core/level/services/level-captures";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { LevelWeatherPlaybackService } from "@/core/level/services/level-weather-playback";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { CAPTURE_LEVEL_MAP_KEYBIND_COMMAND } from "@/tools/level-viewer/commands";
import { describeLevelCaptureOutcome } from "@/tools/level-viewer/lib/capture/describe-level-capture-outcome";
import { toLevelViewerFileStem, toLevelViewerLevelName } from "@/tools/level-viewer/lib/files/level-viewer-file-stem";
import { readLevelViewerImage } from "@/tools/level-viewer/lib/files/level-viewer-image";
import {
  ELevelMapArea,
  ELevelMapLook,
  ILevelMapParameters,
  ILevelMapRect,
  ILevelMapVolume,
  isLevelMapCapturable,
  toDefaultLevelMapParameters,
  toLevelMapAreaRect,
  toLevelMapRect,
  toLevelMapSize,
  toLevelMapSupersampling,
  toLevelMapViewRect,
  toLevelMapVolume,
  toRenderMapCapture,
} from "@/tools/level-viewer/lib/map/level-map-capture";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";
import { LevelViewerRecordingService } from "@/tools/level-viewer/services/level-viewer-recording";

/** The weather cycle `CDemoRecord` captures a level map under. */
const MAP_WEATHER_CYCLE: string = "map";

/**
 * The level viewer's captures of a level map: the dialog's parameters, and the capture run as a job under the look
 * asked for with the view put back after. What a capture wrote is `LevelViewerCaptureResultService`'s.
 */
@Injectable()
export class LevelViewerCaptureService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The capture's job: its progress, and stopping it. */
  public readonly operation: JobOperation<CaptureOutcome> = new JobOperation(this.log, {
    kinds: [LEVELS_JOB_CAPTURE_MAP],
  });

  @RefObservable()
  public isOpen: boolean = false;

  /** What the next map takes, set when the dialog opens. */
  @RefObservable()
  public mapParameters: Nullable<ILevelMapParameters> = null;

  /** Whether a capture has the view, from its look applied until the view is put back as it was. */
  @RefObservable()
  private isViewHeld: boolean = false;

  /** Tells what fails around a capture's job: naming its file, applying its look and putting the view back. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly capturesService: LevelCapturesService = inject(LevelCapturesService),
    private readonly weatherPlaybackService: LevelWeatherPlaybackService = inject(LevelWeatherPlaybackService),
    private readonly viewService: LevelViewService = inject(LevelViewService),
    private readonly cameraService: LevelCameraService = inject(LevelCameraService),
    private readonly weatherService: LevelWeatherService = inject(LevelWeatherService),
    private readonly resultService: LevelViewerCaptureResultService = inject(LevelViewerCaptureResultService),
    private readonly recordingService: LevelViewerRecordingService = inject(LevelViewerRecordingService)
  ) {}

  /** The level open, or null for none. */
  @Computed()
  public get level(): Nullable<SelectedLevelDescription> {
    return this.loadService.level.value?.selected.value ?? null;
  }

  /** Where the open level's `level.ltx` places its map, or null where it places none or it is not read yet. */
  @Computed()
  public get levelMap(): Nullable<LevelMapDescription> {
    return this.loadService.levelMap.value;
  }

  /** Where the open level's `level.ltx` lays its map, or null where it lays none. */
  @Computed()
  public get levelMapRect(): Nullable<ILevelMapRect> {
    return toLevelMapRect(this.levelMap);
  }

  /** The box the open level's sectors cover, engine space, or null for none. */
  @Computed()
  public get volume(): Nullable<ILevelMapVolume> {
    return toLevelMapVolume(this.level?.bounds ?? null);
  }

  /**
   * Whether a capture runs, from its look applied until the view is put back, or a capture job found running.
   */
  @Computed()
  public get isCapturing(): boolean {
    return this.isViewHeld || this.operation.isRunning;
  }

  /**
   * Whether the dialog can open: the level open has sectors that cover a box to map, and no capture or recording runs.
   */
  @Computed()
  public get canOpen(): boolean {
    return this.volume !== null && !this.isCapturing && !this.recordingService.isRecording;
  }

  /** Whether the parameters ask for a map that can be captured, and no capture runs. */
  @Computed()
  public get canCapture(): boolean {
    return !this.isCapturing && this.mapParameters !== null && isLevelMapCapturable(this.mapParameters);
  }

  /** The map's pixels across and down the parameters ask for, or null with none. */
  @Computed()
  public get mapSize(): Nullable<[number, number]> {
    return this.mapParameters ? toLevelMapSize(this.mapParameters.rect, this.mapParameters.longSide) : null;
  }

  /** Opens the dialog on the defaults: the level's map where it lays one, its whole box otherwise. */
  @KeybindCommand(CAPTURE_LEVEL_MAP_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerCaptureService) => service.canOpen,
  })
  public open(): void {
    const volume: Nullable<ILevelMapVolume> = this.volume;

    if (!volume || !this.canOpen) {
      return;
    }

    runInAction(() => {
      this.resultService.reset();
      this.mapParameters = toDefaultLevelMapParameters(this.levelMapRect, volume);
      this.isOpen = true;
    });
  }

  /** Closes the dialog, letting what it showed go; nothing while a capture or an export runs. */
  @BoundAction()
  public close(): void {
    if (!this.isCapturing && !this.resultService.isExporting) {
      this.isOpen = false;
      this.resultService.show(null);
    }
  }

  /**
   * @param patch - What of the map's parameters changes; a new size takes its default supersampling unless it says
   *   one.
   */
  @BoundAction()
  public setMapParameters(patch: Partial<ILevelMapParameters>): void {
    if (!this.mapParameters) {
      return;
    }

    const supersampling: number =
      patch.supersampling ??
      (patch.longSide === undefined ? this.mapParameters.supersampling : toLevelMapSupersampling(patch.longSide));

    this.mapParameters = { ...this.mapParameters, ...patch, supersampling };
  }

  /**
   * @param area - Where the map's area comes from from now on.
   */
  @BoundAction()
  public setArea(area: ELevelMapArea): void {
    const volume: Nullable<ILevelMapVolume> = this.volume;

    if (this.mapParameters && volume) {
      this.mapParameters = {
        ...this.mapParameters,
        area,
        rect: toLevelMapAreaRect(area, this.levelMapRect, volume, this.mapParameters.rect),
      };
    }
  }

  /** Takes a custom area from the ground about the camera. */
  @BoundAction()
  public takeAreaFromView(): void {
    const camera: Nullable<ILevelCamera> = this.cameraService.reading;

    if (this.mapParameters && camera) {
      this.mapParameters = {
        ...this.mapParameters,
        area: ELevelMapArea.CUSTOM,
        rect: toLevelMapViewRect(camera.position, this.mapParameters.bottom),
      };
    }
  }

  /** Cuts the level away above the camera's height. */
  @BoundAction()
  public takeTopFromCamera(): void {
    const camera: Nullable<ILevelCamera> = this.cameraService.reading;

    if (this.mapParameters && camera) {
      this.mapParameters = {
        ...this.mapParameters,
        top: Math.max(camera.position.y, this.mapParameters.bottom + 1),
      };
    }
  }

  /** Puts the map's heights back to the level's whole box. */
  @BoundAction()
  public resetHeights(): void {
    const volume: Nullable<ILevelMapVolume> = this.volume;

    if (this.mapParameters && volume) {
      this.mapParameters = { ...this.mapParameters, bottom: volume.bottom, top: volume.top };
    }
  }

  /**
   * Captures the map the parameters ask for into the screenshots directory, then reads it back for the dialog: under
   * the look it asks for, the weather held meanwhile, and the view put back after, however it ends.
   */
  @LeadingFlow()
  public *capture(): TFlow {
    const parameters: Nullable<ILevelMapParameters> = this.mapParameters;

    if (!parameters || !this.canCapture) {
      return;
    }

    const options: ILevelViewOptions = this.viewService.options;
    const weather: ILevelSavedWeather = this.weatherService.hold();
    const stem: string = toLevelViewerFileStem(toLevelViewerLevelName(this.level?.source), new Date());

    this.isViewHeld = true;

    try {
      const path: string = yield* call(levelsCommands.findScreenshotPath(`map_${stem}`));

      yield* call(this.applyMapLook(parameters, options));

      this.log.info("Capturing a level map:", path);

      const completion: Nullable<TCommandCompletion<CaptureOutcome>> = yield* this.operation.run({
        kind: LEVELS_JOB_CAPTURE_MAP,
        invoke: async (id, progress): Promise<CaptureOutcome> => {
          const outcome: Nullable<CaptureOutcome> = await this.capturesService.captureMap(
            toRenderMapCapture(parameters),
            path,
            { id, progress }
          );

          if (!outcome) {
            throw new XrfApplicationError("The level viewer has no viewport attached to capture a level map in");
          }

          return outcome;
        },
        describe: (outcome: IJobOutcome<CaptureOutcome>): IJobNotice => describeLevelCaptureOutcome(path, outcome),
      });

      // A job that failed or stopped is told by its own notice.
      if (completion?.result?.outcome === EJobOutcome.COMPLETED) {
        this.resultService.show({ image: yield* call(readLevelViewerImage(path)), area: parameters.rect });
        this.log.info("Captured a level map:", path);
        void this.resultService.drawAnnotations();
      }
    } catch (error: unknown) {
      this.fail("capture the level map", error);
    } finally {
      yield* call(this.restoreLook(options, weather));
      this.isViewHeld = false;
    }
  }

  /** Stops the capture running, which writes nothing. */
  public stop(): void {
    this.operation.cancel();
  }

  /**
   * Shows and lights the view as a map's look asks: the map's weather, or the view's own as the hold keeps it.
   *
   * @param parameters - The map's parameters.
   * @param options - The view's options as they stand, which the switches change.
   */
  private async applyMapLook(parameters: ILevelMapParameters, options: ILevelViewOptions): Promise<void> {
    const { isSpawned, isWatered, isShadowed, look } = parameters;

    this.viewService.setOptions({
      ...options,
      isSpawnedProps: isSpawned && options.isSpawnedProps,
      isSpawnedItems: isSpawned && options.isSpawnedItems,
      isSpawnedWeapons: isSpawned && options.isSpawnedWeapons,
      isSpawnedLamps: isSpawned && options.isSpawnedLamps,
      isWaterVisible: isWatered,
      isShadowed,
    });

    if (look === ELevelMapLook.CURRENT_VIEW) {
      return;
    }

    try {
      await flowResult(this.weatherService.cutTo(MAP_WEATHER_CYCLE));
    } catch (error: unknown) {
      // A game with no map weather is captured under its own at noon, its clock held there.
      this.log.warn("No map weather to capture under, the current one at noon instead:", error);
      this.weatherPlaybackService.seek(LEVEL_WEATHER_NOON);
    }
  }

  /**
   * Puts the view back as it was before the capture; a weather that cannot be played again is noticed.
   *
   * @param options - Its options then.
   * @param weather - Its weather then.
   */
  private async restoreLook(options: ILevelViewOptions, weather: ILevelSavedWeather): Promise<void> {
    this.viewService.setOptions(options);

    try {
      await flowResult(this.weatherService.release(weather));
    } catch (error: unknown) {
      this.fail("put the weather back", error);
    } finally {
      this.weatherPlaybackService.seek(weather.time);
    }
  }

  /**
   * @param what - What failed, as a sentence goes on from "Could not": `capture the level map`.
   * @param error - Why.
   */
  private fail(what: string, error: unknown): void {
    const failure: Error = transformError(error);

    this.log.error(`Failed to ${what}:`, failure);
    this.reporter.notify(ENotificationSeverity.ERROR, { details: failure.message, title: `Could not ${what}` });
  }
}
