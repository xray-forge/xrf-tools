import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, Computed, flowResult, RefObservable, runInAction } from "@wirestate/mobx";
import { transformError, XrfApplicationError } from "@xrf/errors";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { LEVELS_JOB_CAPTURE_MAP } from "@xrf/ipc/types/xrf-editor-levels";
import { CaptureOutcome } from "@xrf/ipc/types/xrf-editor-render";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LEVEL_MAP_WEATHER_CYCLE, LevelMapRequest } from "@xrf/ipc/types/xrf-level-map-renderer";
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
import { CommandOperation } from "@/core/operations/lib/command-operation";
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
  IPlannedLevelMap,
  toDefaultLevelMapParameters,
  toLevelMapAreaRect,
  toLevelMapRect,
  toLevelMapRequest,
  toLevelMapViewRect,
  toLevelMapVolume,
} from "@/tools/level-viewer/lib/map/level-map-capture";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";
import { LevelViewerRecordingService } from "@/tools/level-viewer/services/level-viewer-recording";

/**
 * Service that captures level maps: it holds the dialog's parameters and runs the capture as a job.
 *
 * A capture changes the view to the map's look and restores it afterwards. `LevelViewerCaptureResultService` holds the
 * captured map.
 */
@Injectable()
export class LevelViewerCaptureService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Capture job, with its progress and cancellation. */
  public readonly operation: JobOperation<CaptureOutcome> = new JobOperation(this.log, {
    kinds: [LEVELS_JOB_CAPTURE_MAP],
  });

  /** Last plan the backend answered; until it answers again, it is of earlier parameters. */
  public readonly planned: CommandOperation<IPlannedLevelMap> = new CommandOperation(this.log);

  @RefObservable()
  public isOpen: boolean = false;

  /** Parameters of the next map, set when the dialog opens. */
  @RefObservable()
  public mapParameters: Nullable<ILevelMapParameters> = null;

  /** Whether a capture has changed the view and not restored it yet. */
  @RefObservable()
  private isViewHeld: boolean = false;

  /** Reports failures around the job: naming the file, applying the look and restoring the view. */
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

  /**
   * Open level, or null for none.
   */
  @Computed()
  public get level(): Nullable<SelectedLevelDescription> {
    return this.loadService.level.value?.selected.value ?? null;
  }

  /**
   * Map placement in the open level's `level.ltx`, or null without one or before it is read.
   */
  @Computed()
  public get levelMap(): Nullable<LevelMapDescription> {
    return this.loadService.levelMap.value;
  }

  /**
   * Area of the open level's own map, or null without one.
   */
  @Computed()
  public get levelMapRect(): Nullable<ILevelMapRect> {
    return toLevelMapRect(this.levelMap);
  }

  /**
   * Box around the open level's sectors, in engine space, or null for none.
   */
  @Computed()
  public get volume(): Nullable<ILevelMapVolume> {
    return toLevelMapVolume(this.level?.bounds ?? null);
  }

  /**
   * Whether a capture runs, from changing the view until it is restored, including a job found running.
   */
  @Computed()
  public get isCapturing(): boolean {
    return this.isViewHeld || this.operation.isRunning;
  }

  /**
   * Whether the dialog can open: the level has a box to map, and no capture or recording runs.
   */
  @Computed()
  public get canOpen(): boolean {
    return this.volume !== null && !this.isCapturing && !this.recordingService.isRecording;
  }

  /**
   * Whether the backend has planned a map of the current parameters, and no capture runs.
   */
  @Computed()
  public get canCapture(): boolean {
    const planned: Nullable<IPlannedLevelMap> = this.planned.value;

    return (
      !this.isCapturing &&
      this.mapParameters !== null &&
      planned !== null &&
      planned.plan !== null &&
      comparer.structural(planned.request, toLevelMapRequest(this.mapParameters))
    );
  }

  /**
   * Opens the dialog with default parameters: the level's own map, or its whole box when it has none.
   */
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
      this.mapParameters = null;
      this.changeParameters(toDefaultLevelMapParameters(this.levelMapRect, volume));
      this.isOpen = true;
    });
  }

  /**
   * Closes the dialog and clears the captured map. It does nothing during a capture or an export.
   */
  @BoundAction()
  public close(): void {
    if (!this.isCapturing && !this.resultService.isExporting) {
      this.isOpen = false;
      this.resultService.show(null);
    }
  }

  /**
   * Changes the map's parameters.
   *
   * A new size also returns to its default supersampling, unless the patch has one.
   *
   * @param patch - Parameters to change.
   */
  @BoundAction()
  public setMapParameters(patch: Partial<ILevelMapParameters>): void {
    if (this.mapParameters) {
      const supersampling: Nullable<number> = patch.longSide === undefined ? this.mapParameters.supersampling : null;

      this.changeParameters({ ...this.mapParameters, supersampling, ...patch });
    }
  }

  /**
   * Changes the source of the map's area.
   */
  @BoundAction()
  public setArea(area: ELevelMapArea): void {
    const volume: Nullable<ILevelMapVolume> = this.volume;

    if (this.mapParameters && volume) {
      this.changeParameters({
        ...this.mapParameters,
        area,
        rect: toLevelMapAreaRect(area, this.levelMapRect, volume, this.mapParameters.rect),
      });
    }
  }

  /**
   * Sets a custom area from the ground around the camera.
   */
  @BoundAction()
  public takeAreaFromView(): void {
    const camera: Nullable<ILevelCamera> = this.cameraService.reading;

    if (this.mapParameters && camera) {
      this.changeParameters({
        ...this.mapParameters,
        area: ELevelMapArea.CUSTOM,
        rect: toLevelMapViewRect(camera.position, this.mapParameters.bottom),
      });
    }
  }

  /**
   * Sets the map's top to the camera's height, so everything above it is cut away.
   */
  @BoundAction()
  public takeTopFromCamera(): void {
    const camera: Nullable<ILevelCamera> = this.cameraService.reading;

    if (this.mapParameters && camera) {
      this.changeParameters({
        ...this.mapParameters,
        top: Math.max(camera.position.y, this.mapParameters.bottom + 1),
      });
    }
  }

  /**
   * Resets the map's heights to the level's whole box.
   */
  @BoundAction()
  public resetHeights(): void {
    const volume: Nullable<ILevelMapVolume> = this.volume;

    if (this.mapParameters && volume) {
      this.changeParameters({ ...this.mapParameters, bottom: volume.bottom, top: volume.top });
    }
  }

  /**
   * Captures a map into the screenshots directory and reads it back for the dialog.
   *
   * The view gets the map's look and its weather is held during the capture. Both are restored afterwards, even when
   * the capture fails.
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
            toLevelMapRequest(parameters),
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

      // The job reports a failure or a stop in its own notice.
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

  /**
   * Stops the running capture, which then writes nothing.
   */
  public stop(): void {
    this.operation.cancel();
  }

  /**
   * Sets the map's parameters, and plans the map again when its request changes.
   */
  @BoundAction()
  private changeParameters(parameters: ILevelMapParameters): void {
    const previous: Nullable<LevelMapRequest> = this.mapParameters && toLevelMapRequest(this.mapParameters);
    const request: LevelMapRequest = toLevelMapRequest(parameters);

    this.mapParameters = parameters;

    if (!comparer.structural(previous, request)) {
      void this.plan(request);
    }
  }

  /**
   * Asks the backend to plan a map. The previous plan stays until it answers.
   */
  @LatestFlow()
  private *plan(request: LevelMapRequest): TFlow {
    yield* this.planned.run({
      name: "Plan level map",
      command: async () => ({ ...(await levelsCommands.planMap(request)), request }),
      failure: "Could not plan the level map",
    });
  }

  /**
   * Applies a map's look to the view: the map's weather or the view's held one, and the switches of what is drawn.
   *
   * @param parameters - Parameters of the map.
   * @param options - Current options of the view, which the switches change.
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
      await flowResult(this.weatherService.cutTo(LEVEL_MAP_WEATHER_CYCLE));
    } catch (error: unknown) {
      // A game without a map weather is captured in its current one, held at noon.
      this.log.warn("No map weather to capture under, the current one at noon instead:", error);
      this.weatherPlaybackService.seek(LEVEL_WEATHER_NOON);
    }
  }

  /**
   * Restores the view after a capture, with a notice when its weather cannot be played again.
   *
   * @param options - Options of the view before the capture.
   * @param weather - Weather of the view before the capture.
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
   * Reports a failure.
   *
   * @param what - Failed action, as it follows "Could not": `capture the level map`.
   * @param error - Cause of the failure.
   */
  private fail(what: string, error: unknown): void {
    const failure: Error = transformError(error);

    this.log.error(`Failed to ${what}:`, failure);
    this.reporter.notify(ENotificationSeverity.ERROR, { details: failure.message, title: `Could not ${what}` });
  }
}
