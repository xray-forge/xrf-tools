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

/** Timed reports waited for once the GPU timing is switched on: the first may still hold frames from before it. */
const TIMED_REPORTS: number = 2;

/** Milliseconds a screenshot waits for its timed reports before it reports the frame as it stands. */
const TIMED_REPORTS_TIMEOUT: number = 3000;

/** A wait for a timed frame report, and what ends it at once. */
interface ITimedFrameWait {
  frame: Promise<RenderFrameReport>;
  stop: () => void;
}

/**
 * The level viewer's screenshots: the viewport's finished frame saved at once to the screenshots directory, one at a
 * time, with a report beside it of the view it shows and what its frame cost, its passes timed on the GPU for it.
 */
@Injectable()
export class LevelViewerScreenshotService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The last screenshot taken, until it is deleted; the one before it shown while another is taken. */
  public readonly shot: CommandOperation<ILevelViewerScreenshot> = new CommandOperation(this.log);

  /** The last screenshot's report, once written beside it. */
  public readonly report: CommandOperation<ILevelViewerScreenshotReportFile> = new CommandOperation(this.log);

  /** Whether the last screenshot is shown whole, in its dialog. */
  @RefObservable()
  public isShown: boolean = false;

  /** Reports what is done with a screenshot taken: deleting, showing, copying and saving it. */
  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  /** Deletes, shows, copies and saves the last screenshot. */
  private readonly shotFile: WrittenFileActions<ILevelViewerScreenshot> = new WrittenFileActions(this.reporter, {
    nouns: { name: "screenshot" },
    current: () => this.shot.value,
    toPath: ({ path }) => path,
  });

  /** Shows the last screenshot's report. */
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

  /** Whether a screenshot is being taken or its report written, during which another is not taken. */
  @Computed()
  public get isTaking(): boolean {
    return this.shot.isLoading || this.report.isLoading;
  }

  /** Whether a screenshot can be taken now: a level is open, none is being taken, and no recording runs. */
  @Computed()
  public get canTake(): boolean {
    return !this.isTaking && this.snapshotService.level !== null && !this.recordingService.isRecording;
  }

  /**
   * @param isShown - Whether to show the last screenshot whole.
   */
  @BoundAction()
  public setShown(isShown: boolean): void {
    this.isShown = isShown && this.shot.value !== null;
  }

  /**
   * Saves the viewport's next finished frame to the screenshots directory, then its report once its frame's cost is
   * read; the passes are timed on the GPU meanwhile, the timing setting left as it is. A failure of either is noticed
   * apart, and a screenshot whose report failed is kept.
   *
   * @returns The screenshot, or null where none was taken: no level is open, or it failed; a call while one is being
   *   taken answers that one's.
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
    // Timed from now, so its reports come in while the screenshot is read back.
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

  /** Deletes the last screenshot and its report for good. */
  @LeadingFlow()
  public *remove(): TFlow {
    if (yield* this.shotFile.remove((shot: ILevelViewerScreenshot) => levelsCommands.deleteScreenshot(shot.path))) {
      this.forget();
    }
  }

  /** Shows the last screenshot selected in its directory. */
  @LeadingFlow()
  public *reveal(): TFlow {
    yield* this.shotFile.reveal();
  }

  /** Shows the last screenshot's report selected in its directory, once it is written. */
  @LeadingFlow()
  public *revealReport(): TFlow {
    yield* this.reportFile.reveal();
  }

  /** Puts the last screenshot's path on the clipboard. */
  @LeadingFlow()
  public *copyPath(): TFlow {
    yield* this.shotFile.copyPath();
  }

  /** Puts the last screenshot's image on the clipboard. */
  @LeadingFlow()
  public *copyImage(): TFlow {
    yield* this.shotFile.copyImage((shot: ILevelViewerScreenshot) => shot);
  }

  /** Copies the last screenshot where a save dialog answers. */
  @LeadingFlow()
  public *saveAs(): TFlow {
    yield* this.shotFile.attempt(
      "Save screenshot as",
      "Could not save the screenshot",
      (shot: ILevelViewerScreenshot) => this.saveCopy(shot)
    );
  }

  /**
   * Saves the viewport's next finished frame under a free name in the screenshots directory and reads it back.
   *
   * @param stem - What the file is named for.
   * @returns The screenshot, with the view as it stood for its frame.
   */
  private async save(stem: string): Promise<ILevelViewerScreenshot> {
    const path: string = await levelsCommands.findScreenshotPath(stem);
    // The view as it stands for the frame asked for next, before the camera moves on.
    const view: ILevelViewerSnapshot = this.snapshotService.describe(null);

    if (!(await this.capturesService.saveScreenshot(path))) {
      throw new XrfApplicationError("The level viewer has no viewport attached");
    }

    return { ...(await readLevelViewerImage(path)), view };
  }

  /** Copies `shot` where a save dialog answers, if it answers. */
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
   * Writes a screenshot's report beside it.
   *
   * @param shot - The screenshot.
   * @param build - The build that drew it, once read.
   * @param timedFrame - What its frame cost, once its passes are timed.
   * @param isTimingSwitched - Whether the GPU timing was switched on for it alone.
   * @returns Where the report was written, and the frame's cost it holds.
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

  /** Lets the last screenshot and its report go, a take still running included. */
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
   * The viewport's frame report once its passes are timed, or the latest one should no timed report come in time; or
   * the latest one at once where the wait is stopped, for a screenshot that ended before it came.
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
