import { Channel } from "@tauri-apps/api/core";
import { inject, Injectable, OnActivation, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { RecordingAvailability, RecordingOutcome, RecordingProgress } from "@xrf/ipc/types/xrf-editor-levels";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { LevelCapturesService } from "@/core/level/services/level-captures";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { RECORD_LEVEL_KEYBIND_COMMAND } from "@/tools/level-viewer/commands";
import { toLevelViewerFileStem } from "@/tools/level-viewer/lib/files/level-viewer-file-stem";
import { WrittenFileActions } from "@/tools/level-viewer/lib/files/written-file-actions";
import { LevelViewerRecordingReadout } from "@/tools/level-viewer/lib/recording/level-viewer-recording-readout";
import { LevelViewerSnapshotService } from "@/tools/level-viewer/services/level-viewer-snapshot";

/**
 * Service that records the viewport with its sound into a video in the recordings directory, one recording at a time.
 *
 * The sound continues when another window takes the focus. Recording is disabled, with a reason, on a machine that
 * cannot record.
 */
@Injectable()
export class LevelViewerRecordingService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Whether this machine can record, or null before it is checked. */
  @RefObservable()
  public availability: Nullable<RecordingAvailability> = null;

  /** Path of the running recording, or null for none. */
  @RefObservable()
  public file: Nullable<string> = null;

  /** Last progress report of the running recording, or null before its first. */
  @RefObservable()
  public progress: Nullable<RecordingProgress> = null;

  /** Last written recording. */
  @RefObservable()
  public outcome: Nullable<RecordingOutcome> = null;

  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  private readonly outcomeFile: WrittenFileActions<RecordingOutcome> = new WrittenFileActions(this.reporter, {
    nouns: { name: "recording" },
    current: () => this.outcome,
    toPath: ({ file }) => file,
  });

  public constructor(
    private readonly capturesService: LevelCapturesService = inject(LevelCapturesService),
    private readonly snapshotService: LevelViewerSnapshotService = inject(LevelViewerSnapshotService)
  ) {}

  @OnActivation()
  public onActivation(): void {
    void this.describe();
  }

  @OnDeactivation()
  public onDeactivation(): void {
    if (this.isRecording) {
      void levelsCommands.stopRecording().catch(() => null);
    }
  }

  @Computed()
  public get isRecording(): boolean {
    return this.file !== null;
  }

  /**
   * Whether a recording can start: the machine can record, a level is open, and none runs.
   */
  @Computed()
  public get canStart(): boolean {
    return this.availability?.isAvailable === true && this.snapshotService.level !== null && !this.isRecording;
  }

  /**
   * Starts a recording, or stops the running one.
   *
   * It shares one lane with {@link start} and {@link stop}, since the backend keeps one recording: a call joins a start
   * or stop that is still in progress.
   */
  @KeybindCommand(RECORD_LEVEL_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerRecordingService) => service.isRecording || service.canStart,
  })
  @LeadingFlow<LevelViewerRecordingService>("file")
  public *toggle(): TFlow {
    if (this.isRecording) {
      yield* this.finish();
    } else {
      yield* this.record();
    }
  }

  /**
   * Starts recording the viewport into a new file named after the level and the time.
   */
  @LeadingFlow<LevelViewerRecordingService>("file")
  public *start(): TFlow<Nullable<string>> {
    return yield* this.record();
  }

  /**
   * Stops the recording and finishes its file, which a toast reports.
   */
  @LeadingFlow<LevelViewerRecordingService>("file")
  public *stop(): TFlow<Nullable<RecordingOutcome>> {
    return yield* this.finish();
  }

  /**
   * Deletes the last recording permanently.
   */
  @LeadingFlow()
  public *remove(): TFlow {
    if (yield* this.outcomeFile.remove(({ file }: RecordingOutcome) => levelsCommands.deleteRecording(file))) {
      this.forget();
    }
  }

  /**
   * Shows the last recording selected in its directory.
   */
  @LeadingFlow()
  public *reveal(): TFlow {
    yield* this.outcomeFile.reveal();
  }

  /**
   * Copies the last recording's path to the clipboard.
   */
  @LeadingFlow()
  public *copyPath(): TFlow {
    yield* this.outcomeFile.copyPath();
  }

  private *record(): TFlow<Nullable<string>> {
    const level: Nullable<string> = this.snapshotService.level;

    if (!this.canStart || !level) {
      return null;
    }

    const progress: Channel<RecordingProgress> = new Channel<RecordingProgress>();
    const name: string = toLevelViewerFileStem(level, new Date());

    progress.onmessage = (told: RecordingProgress) => this.follow(told);
    this.prepare();

    const started: TCommandCompletion<Nullable<string>> = yield* this.reporter.run({
      name: "Start recording",
      subject: name,
      command: () => this.capturesService.startRecording(name, progress),
      failure: "Could not start recording",
    });

    if (started.result) {
      this.begin(started.result);

      // A recording can end before its start answers, such as when another long job blocks it.
      if (this.progress?.ended) {
        yield* this.finish();
      }
    }

    return this.file;
  }

  private *finish(): TFlow<Nullable<RecordingOutcome>> {
    if (!this.isRecording) {
      return null;
    }

    const stopped: TCommandCompletion<RecordingOutcome> = yield* this.reporter.run({
      name: "Stop recording",
      subject: this.file,
      command: () => levelsCommands.stopRecording(),
      failure: "Could not finish the recording",
      // A notice is added only for drops, since a toast disappears.
      success: (outcome: RecordingOutcome) =>
        LevelViewerRecordingReadout.hasDrops(outcome)
          ? {
              title: "Recorded with drops",
              details: `${outcome.file} · ${LevelViewerRecordingReadout.describeOutcome(outcome)}`,
              severity: ENotificationSeverity.WARNING,
            }
          : null,
    });

    this.end(stopped.result);

    return stopped.result;
  }

  private async describe(): Promise<void> {
    const availability: RecordingAvailability = await levelsCommands
      .describeRecording()
      .catch((error: unknown) => ({ isAvailable: false, reason: String(error) }));

    this.setAvailability(availability);
  }

  @BoundAction()
  private setAvailability(availability: RecordingAvailability): void {
    this.availability = availability;
  }

  @BoundAction()
  private prepare(): void {
    this.progress = null;
  }

  @BoundAction()
  private begin(file: string): void {
    this.file = file;
  }

  @BoundAction()
  private end(outcome: Nullable<RecordingOutcome>): void {
    this.file = null;
    this.outcome = outcome ?? this.outcome;
  }

  @BoundAction()
  private forget(): void {
    this.outcome = null;
  }

  /**
   * Stores a progress report and stops a recording that ended by itself.
   *
   * One that ends while it is starting is finished by the start, since this stop joins the same lane.
   */
  @BoundAction()
  private follow(told: RecordingProgress): void {
    this.progress = told;

    if (told.ended !== null && this.isRecording) {
      this.log.warn("The recording ended by itself:", told.ended);
      void this.stop();
    }
  }
}
