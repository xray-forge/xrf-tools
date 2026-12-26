import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, reaction, RefObservable } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { cancelFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { BuildInfo } from "@xrf/ipc/types/xrf-build-info";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { RenderFrameReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { LevelCapturesService } from "@/core/level/services/level-captures";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { askToSave } from "@/core/path/native-dialog";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { noop } from "@/lib/callbacks/noop";
import { TAKE_LEVEL_SCREENSHOT_KEYBIND_COMMAND } from "@/tools/level-viewer/commands";
import { toLevelViewerFileStem } from "@/tools/level-viewer/lib/files/level-viewer-file-stem";
import { readLevelViewerImage } from "@/tools/level-viewer/lib/files/level-viewer-image";
import { WrittenFileActions } from "@/tools/level-viewer/lib/files/written-file-actions";
import {
  ILevelViewerScreenshot,
  ILevelViewerScreenshotReport,
  ILevelViewerScreenshotReportFile,
} from "@/tools/level-viewer/lib/screenshot/level-viewer-screenshot";
import {
  ILevelViewerSnapshot,
  serializeLevelViewerSnapshot,
} from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot";
import { LevelViewerRecordingService } from "@/tools/level-viewer/services/level-viewer-recording";
import { LevelViewerSnapshotService } from "@/tools/level-viewer/services/level-viewer-snapshot";

/**
 * Timed reports to wait for after GPU timing is enabled; the first may still include untimed frames.
 */
const TIMED_REPORTS: number = 2;

/**
 * Longest wait for the timed reports in milliseconds, after which the latest frame is reported.
 */
const TIMED_REPORTS_TIMEOUT: number = 3000;

/**
 * Wait for a timed frame report, with a function that ends it at once.
 */
interface ITimedFrameWait {
  frame: Promise<RenderFrameReport>;
  stop: () => void;
}

/**
 * Service that saves the viewport's finished frame to the screenshots directory, one at a time.
 *
 * Each screenshot gets a report beside it with the view and the frame's cost, including the GPU time of its passes.
 */
@Injectable()
export class LevelViewerScreenshotService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Last screenshot until it is deleted; it stays shown while another is taken. */
  public readonly shot: CommandOperation<ILevelViewerScreenshot> = new CommandOperation(this.log);

  /** Report of the last screenshot, once it is written. */
  public readonly report: CommandOperation<ILevelViewerScreenshotReportFile> = new CommandOperation(this.log);

  /** Whether the dialog shows the last screenshot in full size. */
  @RefObservable()
  public isShown: boolean = false;

  /** Reports the actions on a screenshot: deleting, revealing, copying and saving it. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  /** Delete, reveal, copy and save actions on the last screenshot. */
  private readonly shotFile: WrittenFileActions<ILevelViewerScreenshot> = new WrittenFileActions(this.reporter, {
    nouns: { name: "screenshot" },
    current: () => this.shot.value,
    toPath: ({ path }) => path,
  });

  /** Reveal action on the last screenshot's report. */
  private readonly reportFile: WrittenFileActions<ILevelViewerScreenshotReportFile> = new WrittenFileActions(
    this.reporter,
    {
      nouns: { name: "screenshot report", notice: "screenshot's report" },
      current: () => this.report.value,
      toPath: ({ path }) => path,
    }
  );

  public constructor(
    private readonly capturesService: LevelCapturesService = inject(LevelCapturesService),
    private readonly nativeViewportService: NativeViewportService = inject(NativeViewportService),
    private readonly snapshotService: LevelViewerSnapshotService = inject(LevelViewerSnapshotService),
    private readonly renderSettingsService: RenderSettingsService = inject(RenderSettingsService),
    private readonly recordingService: LevelViewerRecordingService = inject(LevelViewerRecordingService),
    private readonly deviceService: RenderDeviceService = inject(RenderDeviceService)
  ) {}

  @OnDeactivation()
  public onDeactivation(): void {
    this.forget();
  }

  /**
   * Whether a screenshot is being taken or its report written, which prevents another one.
   */
  @Computed()
  public get isTaking(): boolean {
    return this.shot.isLoading || this.report.isLoading;
  }

  /**
   * Whether a screenshot can be taken: a level is open, none is being taken, and no recording runs.
   */
  @Computed()
  public get canTake(): boolean {
    return !this.isTaking && this.snapshotService.level !== null && !this.recordingService.isRecording;
  }

  /**
   * Shows or hides the dialog of the last screenshot.
   */
  @BoundAction()
  public setShown(isShown: boolean): void {
    this.isShown = isShown && this.shot.value !== null;
  }

  /**
   * Saves the viewport's next finished frame to the screenshots directory, then writes its report.
   *
   * GPU timing is enabled while the report waits for the frame's cost, without changing the setting. Failures of the
   * screenshot and the report have separate notices, and a failed report keeps the screenshot.
   *
   * @returns The screenshot, or null when it failed or no level is open. A call during a screenshot returns that one.
   */
  @KeybindCommand(TAKE_LEVEL_SCREENSHOT_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerScreenshotService) => service.canTake,
  })
  @LeadingFlow()
  public *take(): TFlow<Nullable<ILevelViewerScreenshot>> {
    const level: Nullable<string> = this.snapshotService.level;

    if (!this.canTake || !level) {
      return null;
    }

    const isTimed: boolean = this.renderSettingsService.renderSettings.isGpuTimed;
    // Enabled before the save, so timed reports arrive while the frame is read back.
    const releaseTiming: () => void = this.renderSettingsService.holdGpuTiming();
    const timedFrame: ITimedFrameWait = isTimed
      ? { frame: Promise.resolve(this.nativeViewportService.frame), stop: noop }
      : this.waitForTimedFrame();
    const build: Promise<Nullable<BuildInfo>> = this.snapshotService.readBuild();
    const previous: Nullable<ILevelViewerScreenshot> = this.shot.value;

    try {
      const taken: TCommandCompletion<ILevelViewerScreenshot> = yield* this.shot.run({
        name: "Take screenshot",
        subject: level,
        command: () => this.save(toLevelViewerFileStem(level, new Date())),
        failure: "Could not take a screenshot",
      });

      if (taken.error) {
        return null;
      }

      if (previous) {
        URL.revokeObjectURL(previous.url);
      }

      this.report.reset();

      yield* this.report.run({
        name: "Write screenshot report",
        subject: taken.result.path,
        command: () => this.writeReport(taken.result, build, timedFrame.frame, !isTimed),
        failure: "Could not write the screenshot's report",
      });

      return taken.result;
    } finally {
      timedFrame.stop();
      releaseTiming();
    }
  }

  /**
   * Deletes the last screenshot and its report permanently.
   */
  @LeadingFlow()
  public *remove(): TFlow {
    if (yield* this.shotFile.remove((shot: ILevelViewerScreenshot) => levelsCommands.deleteScreenshot(shot.path))) {
      this.forget();
    }
  }

  /**
   * Shows the last screenshot selected in its directory.
   */
  @LeadingFlow()
  public *reveal(): TFlow {
    yield* this.shotFile.reveal();
  }

  /**
   * Shows the last screenshot's report selected in its directory, once it is written.
   */
  @LeadingFlow()
  public *revealReport(): TFlow {
    yield* this.reportFile.reveal();
  }

  /**
   * Copies the last screenshot's path to the clipboard.
   */
  @LeadingFlow()
  public *copyPath(): TFlow {
    yield* this.shotFile.copyPath();
  }

  /**
   * Copies the last screenshot's image to the clipboard.
   */
  @LeadingFlow()
  public *copyImage(): TFlow {
    yield* this.shotFile.copyImage((shot: ILevelViewerScreenshot) => shot);
  }

  /**
   * Saves a copy of the last screenshot to a file chosen in a save dialog.
   */
  @LeadingFlow()
  public *saveAs(): TFlow {
    yield* this.shotFile.attempt(
      "Save screenshot as",
      "Could not save the screenshot",
      (shot: ILevelViewerScreenshot) => this.saveCopy(shot)
    );
  }

  /**
   * Saves the viewport's next finished frame under an unused name in the screenshots directory and reads it back.
   *
   * @param stem - Base of the file name.
   * @returns The screenshot with the view of its frame.
   */
  private async save(stem: string): Promise<ILevelViewerScreenshot> {
    const path: string = await levelsCommands.findScreenshotPath(stem);
    // Read before the save, since the camera may move while the frame is saved.
    const view: ILevelViewerSnapshot = this.snapshotService.describe(null);

    if (!(await this.capturesService.saveScreenshot(path))) {
      throw new XrfApplicationError("The level viewer has no viewport attached");
    }

    return { ...(await readLevelViewerImage(path)), view };
  }

  /**
   * Copies a screenshot to a file chosen in a save dialog, unless the dialog is dismissed.
   */
  private async saveCopy(shot: ILevelViewerScreenshot): Promise<void> {
    const path: Nullable<string> = await askToSave({
      filters: [{ extensions: [EXrayExtension.PNG], name: "PNG image" }],
      start: shot.name,
      title: "Save screenshot as",
    });

    if (path) {
      await levelsCommands.copyScreenshot(shot.path, path);
      this.log.info("Saved a screenshot as:", path);
    }
  }

  /**
   * Writes the report of a screenshot beside it.
   *
   * @param shot - Screenshot of the report.
   * @param build - Build that drew it, once it is read.
   * @param timedFrame - Report of its frame, once the passes are timed.
   * @param isTimingSwitched - Whether GPU timing was enabled only for this screenshot.
   * @returns Path of the report and the frame's cost.
   */
  private async writeReport(
    shot: ILevelViewerScreenshot,
    build: Promise<Nullable<BuildInfo>>,
    timedFrame: Promise<RenderFrameReport>,
    isTimingSwitched: boolean
  ): Promise<ILevelViewerScreenshotReportFile> {
    const [built, frame] = await Promise.all([build, timedFrame]);
    const { format, ...view } = shot.view;
    const report: ILevelViewerScreenshotReport = {
      format,
      ...(built ? { build: built } : {}),
      ...view,
      screenshot: { file: shot.name, height: shot.height, isTimingSwitched, width: shot.width },
      frame,
      device: this.deviceService.device,
    };

    return { frame, path: await levelsCommands.writeScreenshotReport(shot.path, serializeLevelViewerSnapshot(report)) };
  }

  /**
   * Clears the last screenshot and its report, and cancels one that is still being taken.
   */
  @BoundAction()
  private forget(): void {
    cancelFlow(this, "take");

    if (this.shot.value) {
      URL.revokeObjectURL(this.shot.value.url);
    }

    this.shot.reset();
    this.report.reset();
    this.isShown = false;
  }

  /**
   * Waits for a frame report with timed passes.
   *
   * It resolves with the latest report when no timed one arrives in time, or at once when the wait is stopped because
   * the screenshot ended first.
   */
  private waitForTimedFrame(): ITimedFrameWait {
    let stop: () => void = noop;

    const frame: Promise<RenderFrameReport> = new Promise((resolve: (frame: RenderFrameReport) => void) => {
      let timed: number = 0;

      const finish = (): void => {
        clearTimeout(timeout);
        dispose();
        resolve(this.nativeViewportService.frame);
      };
      const timeout: ReturnType<typeof setTimeout> = setTimeout(finish, TIMED_REPORTS_TIMEOUT);
      const dispose: () => void = reaction(
        () => this.nativeViewportService.frame,
        (report: RenderFrameReport) => {
          timed = report.isGpuTimed ? timed + 1 : 0;

          if (timed >= TIMED_REPORTS) {
            finish();
          }
        }
      );

      stop = finish;
    });

    return { frame, stop };
  }
}
