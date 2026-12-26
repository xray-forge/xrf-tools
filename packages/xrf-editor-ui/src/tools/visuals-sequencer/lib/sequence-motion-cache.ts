import { BoundAction, Computed, makeObservable, Observable } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { formatDuration } from "@xrf/format";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { requireSessionId } from "@xrf/ipc/session";
import { VisualMotionBake } from "@xrf/ipc/types/xrf-visual";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { VisualLoadService } from "@/core/visuals/services/visual-load";

/**
 * Availability of a motion's description.
 */
export enum ESequenceMotionState {
  DESCRIBING = "describing",
  READY = "ready",
  UNAVAILABLE = "unavailable",
}

/**
 * Description of a motion, or the reason it could not be read.
 */
export interface ISequenceMotion {
  state: ESequenceMotionState;
  /** Reason the motion cannot play, or null when it can or is still being read. */
  reason: Nullable<string>;
  /** Frame count, bone count and duration of the motion, or null until it is read. */
  bake: Nullable<VisualMotionBake>;
}

/**
 * Cache of motion descriptions, which the backend reads one at a time. The renderer bakes a motion itself as it plays.
 *
 * Clearing the cache discards queued reads and the result of the one in progress.
 */
export class SequenceMotionCache {
  private readonly log: Logger = new Logger(__MODULE_NAME__);

  private reading: Promise<void> = Promise.resolve();
  private generation: number = 0;

  @Observable()
  private motionMap: ReadonlyMap<string, ISequenceMotion> = new Map();

  /**
   * Motions keyed by name, shared by every clip that plays the same one.
   */
  @Computed()
  public get motions(): ReadonlyMap<string, ISequenceMotion> {
    return this.motionMap;
  }

  /**
   * Creates an empty cache.
   *
   * @param loadService - Supplies the session of the open model when a queued read starts.
   */
  public constructor(private readonly loadService: VisualLoadService) {
    makeObservable(this);
  }

  /**
   * Queues the read of a motion that is not cached, and marks it as being read at once.
   *
   * A failure is cached too, until the cache is cleared.
   *
   * @param motion - Motion name from the model's motion list.
   * @returns Promise that resolves when the read ends, or at once for a cached motion.
   */
  public async describe(motion: string): Promise<void> {
    if (this.motionMap.has(motion)) {
      return;
    }

    const generation: number = this.generation;

    this.setMotion(motion, { bake: null, reason: null, state: ESequenceMotionState.DESCRIBING });

    this.reading = this.reading.then(() => this.read(motion, generation));

    await this.reading;
  }

  /**
   * Drops the cached motions and discards pending reads.
   *
   * A new read still waits for one already running in the backend.
   */
  @BoundAction()
  public clear(): void {
    this.generation += 1;
    this.motionMap = new Map();
  }

  /**
   * Reads the description of one motion and caches it, unless the cache was cleared since.
   *
   * @param motion - Motion name to describe.
   * @param generation - Cache generation in which the read was queued.
   */
  private async read(motion: string, generation: number): Promise<void> {
    if (generation !== this.generation) {
      return;
    }

    const timer: Timer = new Timer();

    this.log.info("Describing sequencer motion:", motion);

    try {
      const sessionId: string = requireSessionId(this.loadService.visual.value?.selected ?? null);
      const bake: VisualMotionBake = (await visualsCommands.describeMotion(sessionId, motion)).value;

      if (generation === this.generation) {
        this.setMotion(motion, { bake, reason: null, state: ESequenceMotionState.READY });

        this.log.info(
          "Sequencer motion described:",
          motion,
          bake.frameCount,
          "frames,",
          bake.boneCount,
          "bones, in",
          formatDuration(timer.elapsed())
        );
      }
    } catch (error: unknown) {
      const transformed: Error = transformError(error);

      this.log.error(`Failed to describe motion '${motion}':`, "after", formatDuration(timer.elapsed()), transformed);

      if (generation === this.generation) {
        this.setMotion(motion, {
          bake: null,
          reason: transformed.message,
          state: ESequenceMotionState.UNAVAILABLE,
        });
      }
    }
  }

  /**
   * Stores the state of a motion in a new map, so observers are notified.
   *
   * @param motion - Name of the motion.
   * @param state - State to store.
   */
  @BoundAction()
  private setMotion(motion: string, state: ISequenceMotion): void {
    this.motionMap = new Map(this.motionMap).set(motion, state);
  }
}
