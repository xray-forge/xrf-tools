import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, flowResult, Observable } from "@wirestate/mobx";
import { cancelFlows, LeadingFlow, TFlow } from "@xrf/flow";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { VisualMotionBake } from "@xrf/ipc/types/xrf-visual";
import { Logger } from "@xrf/logging";
import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { CommandOperation } from "@/core/operations/lib/command-operation";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { clampMotionFps, MOTION_SAMPLE_FPS } from "@/core/visuals/lib/visual-motion";
import { VisualLoadService } from "@/core/visuals/services/visual-load";

/**
 * Plays the motions of the open visual.
 *
 * The backend bakes a motion for its length, and the playback clock runs here. The renderer poses the model itself from
 * the motion's name and the frame.
 */
@Injectable()
export class VisualMotionService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Posed motion, held in its own session because it belongs to the viewer and not to the model. */
  public readonly posed: SessionRootResource<VisualMotionBake> = new SessionRootResource(this.log, {
    subject: "motion",
    close: visualsCommands.closeMotion,
  });

  /**
   * Names of the motions the open visual can play, listed on demand.
   *
   * Listing reads every animation file the model references, so opening a model does not do it.
   */
  public readonly motions: CommandOperation<Array<string>> = new CommandOperation(this.log);

  private ticker: Nullable<ReturnType<typeof setInterval>> = null;

  @Observable()
  public frame: number = 0;

  @Observable()
  public isPlaying: boolean = false;

  @Observable()
  public isLooping: boolean = true;

  /**
   * Playback rate in frames per second, by default the rate motions are sampled at.
   *
   * It changes only the playback here, not the reported duration, which is the time the engine takes.
   */
  @Observable()
  public fps: number = MOTION_SAMPLE_FPS;

  /**
   * Frame count of the posed motion, or zero when none is posed.
   */
  @Computed()
  public get frameCount(): number {
    return this.posed.value?.frameCount ?? 0;
  }

  public constructor(private readonly loadService: VisualLoadService = inject(VisualLoadService)) {}

  /**
   * Stops playback and drops the posed motion when the tool deactivates.
   */
  @OnDeactivation()
  public onDeactivation(): void {
    this.clear();
  }

  /**
   * Lists the motions of the open visual, unless they are already listed.
   */
  @LeadingFlow("motions")
  public *list(): TFlow {
    const sessionId: Nullable<string> = this.loadService.sessionId;

    if (!sessionId || this.motions.value?.length) {
      return;
    }

    yield* this.motions.run({
      name: "List visual motions",
      subject: sessionId,
      command: () => visualsCommands.listMotions(sessionId).then((listed) => listed.value),
      failure: "Could not list the motions",
    });
  }

  /**
   * Poses a motion and shows it from its first frame.
   *
   * It plays if the previous motion was playing or none was posed, and otherwise stays paused. The previous motion and
   * its frame stay on screen until the new one is baked.
   *
   * @param name - Motion name, as `list` reported it.
   */
  @BoundAction()
  public async open(name: string): Promise<void> {
    const resume: boolean = this.isPlaying || !this.posed.value;
    const sessionId: Nullable<string> = this.loadService.sessionId;

    if (!sessionId) {
      this.log.info("Cannot pose a motion with no visual open:", name);

      return;
    }

    this.stopTicker();
    // The ticker is stopped, and `play` does nothing while this is set.
    this.isPlaying = false;

    // A failed or superseded open is falsy, so only the latest motion shows its first frame.
    if (
      await flowResult(
        this.posed.open(name, (motionId: SessionId) => visualsCommands.openMotion(sessionId, motionId, name))
      )
    ) {
      this.showFirstFrame(resume);
    }
  }

  /**
   * Shows one frame and stops playback, so the ticker does not move a dragged slider.
   */
  @BoundAction()
  public seek(frame: number): void {
    this.stopTicker();
    this.isPlaying = false;
    this.frame = clamp(frame, 0, Math.max(0, this.frameCount - 1));
  }

  @BoundAction()
  public play(): void {
    if (!this.posed.value || this.isPlaying) {
      return;
    }

    // Playing from the last frame restarts the motion.
    if (this.frame >= this.frameCount - 1) {
      this.frame = 0;
    }

    this.isPlaying = true;
    this.startTicker();
  }

  /**
   * Sets the playback rate, which applies at once to a playing motion.
   *
   * @param fps - Frames per second, clamped to the supported range.
   */
  @BoundAction()
  public setFps(fps: number): void {
    this.fps = clampMotionFps(fps);

    if (this.isPlaying) {
      this.startTicker();
    }
  }

  @BoundAction()
  public pause(): void {
    this.stopTicker();
    this.isPlaying = false;
  }

  @BoundAction()
  public toggleLoop(): void {
    this.isLooping = !this.isLooping;
  }

  /**
   * Stops playback, releases the posed motion and clears the motion list, for leaving the tool or opening another
   * model.
   *
   * The playback rate and looping stay, because they are the viewer's preferences.
   */
  @BoundAction()
  public clear(): void {
    cancelFlows(this);
    this.posed.release();

    this.stopTicker();
    this.isPlaying = false;
    this.frame = 0;
    this.motions.reset();
  }

  /**
   * Shows the first frame of the motion just posed.
   *
   * @param resume - Whether to play it.
   */
  @BoundAction()
  private showFirstFrame(resume: boolean): void {
    this.frame = 0;

    if (resume) {
      this.play();
    }
  }

  /**
   * Advances one frame. At the end it wraps when looping and pauses otherwise.
   */
  @BoundAction()
  private advance(): void {
    const last: number = this.frameCount - 1;

    if (last <= 0) {
      return;
    }

    if (this.frame >= last) {
      if (!this.isLooping) {
        return this.pause();
      }

      this.frame = 0;

      return;
    }

    this.frame += 1;
  }

  /**
   * Starts the frame ticker at the current rate, replacing a running one.
   */
  private startTicker(): void {
    this.stopTicker();

    this.ticker = setInterval(() => this.advance(), 1_000 / this.fps);
  }

  private stopTicker(): void {
    if (this.ticker !== null) {
      clearInterval(this.ticker);
      this.ticker = null;
    }
  }
}
