import { inject, Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, Observable } from "@wirestate/mobx";
import { clamp } from "@xrf/math";
import { Nullable, Optional } from "@xrf/types";

import { clampMotionFps, MOTION_SAMPLE_FPS } from "@/core/visuals/lib/visual-motion";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import {
  ESequenceMotionState,
  ISequenceMotion,
  SequenceMotionCache,
} from "@/tools/xray-visuals-sequencer/lib/sequence-motion-cache";

/**
 * Clip of the track, which plays one motion.
 */
export interface ISequenceClip {
  /** Id of the clip, needed because one motion can appear in the track more than once. */
  id: string;
  /** Motion name from the model's motion list. */
  motion: string;
}

/**
 * Holds an ordered track of the open visual's motions and plays it.
 *
 * A clip stores only a motion name. The motion descriptions are cached beside the track, one per name. Playback cuts
 * between clips without blending, since a fade would show a transition the engine never performs.
 */
@Injectable()
export class VisualSequenceService {
  private readonly motionCache: SequenceMotionCache;

  private ticker: Nullable<ReturnType<typeof setInterval>> = null;

  /** Number of the last clip added, from which clip ids are made. */
  private lastClipId: number = 0;

  @Observable()
  public clips: ReadonlyArray<ISequenceClip> = [];

  /** Index of the playing clip in `clips`. */
  @Observable()
  public clipIndex: number = 0;

  /** Shown frame of the playing clip. */
  @Observable()
  public frame: number = 0;

  @Observable()
  public isPlaying: boolean = false;

  @Observable()
  public isLooping: boolean = true;

  /**
   * Playback rate in frames per second, which starts at the sampling rate of motions.
   *
   * It changes only the viewing speed, not the track or its duration.
   */
  @Observable()
  public fps: number = MOTION_SAMPLE_FPS;

  /**
   * Cached motions keyed by name, shared by the track's clips.
   */
  @Computed()
  public get motions(): ReadonlyMap<string, ISequenceMotion> {
    return this.motionCache.motions;
  }

  /**
   * Playing clip, or null when the track is empty.
   */
  @Computed()
  public get clip(): Nullable<ISequenceClip> {
    return this.clips[this.clipIndex] ?? null;
  }

  /**
   * Cached motion of the playing clip, or null when the track is empty.
   */
  @Computed()
  public get playing(): Nullable<ISequenceMotion> {
    const clip: Nullable<ISequenceClip> = this.clip;

    return clip ? (this.motions.get(clip.motion) ?? null) : null;
  }

  /**
   * Name of the motion that poses the model, or null while the playing clip has none ready.
   */
  @Computed()
  public get motion(): Nullable<string> {
    return this.playing?.state === ESequenceMotionState.READY ? (this.playing?.bake?.name ?? null) : null;
  }

  /**
   * Number of frames in the playing clip, or zero while its motion is not ready.
   */
  @Computed()
  public get frameCount(): number {
    return this.playing?.bake?.frameCount ?? 0;
  }

  /**
   * Number of clips in the track that can play.
   */
  @Computed()
  public get playableCount(): number {
    return this.clips.filter((clip: ISequenceClip) => this.isPlayable(clip)).length;
  }

  /**
   * Duration of the whole track in the game, in seconds.
   *
   * It sums the durations of the clips, each at the speed its motion declares. The viewer's playback rate does not
   * change it.
   */
  @Computed()
  public get duration(): number {
    return this.clips.reduce(
      (total: number, clip: ISequenceClip) => total + (this.motions.get(clip.motion)?.bake?.duration ?? 0),
      0
    );
  }

  /**
   * Creates the service with an empty track.
   *
   * @param loadService - Supplies the session of the open model for reading its motions.
   */
  public constructor(loadService: VisualLoadService = inject(VisualLoadService)) {
    this.motionCache = new SequenceMotionCache(loadService);
  }

  /**
   * Clears the track and stops its ticker when the tool is left.
   */
  @OnDeactivation()
  public onDeactivation(): void {
    this.clear();
  }

  /**
   * Appends a clip and starts reading its motion at once, so playback does not stall on reaching it.
   *
   * @param motion - Motion name from the model's motion list.
   */
  @BoundAction()
  public add(motion: string): void {
    this.lastClipId += 1;

    this.clips = [...this.clips, { id: `clip-${this.lastClipId}`, motion }];

    void this.motionCache.describe(motion);
  }

  /**
   * Removes a clip. Playback stays on the playing clip, unless that is the one removed.
   *
   * @param id - Id of the clip to remove.
   */
  @BoundAction()
  public remove(id: string): void {
    const playing: Nullable<ISequenceClip> = this.clip;
    const clips: ReadonlyArray<ISequenceClip> = this.clips.filter((clip: ISequenceClip) => clip.id !== id);

    if (clips.length === this.clips.length) {
      return;
    }

    this.clips = clips;

    // The motion stays cached, since another clip may use it or it may be added again.
    this.follow(playing?.id === id ? null : (playing?.id ?? null));
  }

  /**
   * Moves a clip along the track, stopping at either end.
   *
   * @param id - Id of the clip to move.
   * @param offset - Number of positions to move by, negative towards the start.
   */
  @BoundAction()
  public move(id: string, offset: number): void {
    const from: number = this.clips.findIndex((clip: ISequenceClip) => clip.id === id);

    if (from < 0) {
      return;
    }

    const to: number = clamp(from + offset, 0, this.clips.length - 1);

    if (to === from) {
      return;
    }

    const playing: Nullable<ISequenceClip> = this.clip;
    const clips: Array<ISequenceClip> = [...this.clips];
    const [moved] = clips.splice(from, 1);

    clips.splice(to, 0, moved);

    this.clips = clips;

    // Playback continues with the same clip and frame at its new position.
    this.follow(playing?.id ?? null);
  }

  /**
   * Shows a frame of a clip and stops playback, which would otherwise move a dragged slider.
   *
   * @param clipIndex - Index of the clip in the track.
   * @param frame - Frame of that clip.
   */
  @BoundAction()
  public seek(clipIndex: number, frame: number): void {
    this.stopTicker();

    this.isPlaying = false;
    this.clipIndex = clamp(clipIndex, 0, Math.max(0, this.clips.length - 1));
    this.frame = clamp(frame, 0, Math.max(0, this.frameCount - 1));
  }

  @BoundAction()
  public play(): void {
    if (this.isPlaying || !this.playableCount) {
      return;
    }

    // A track that ran to its end restarts, as a single motion does.
    if (this.isFinished()) {
      this.clipIndex = this.findPlayable(0, 1) ?? 0;
      this.frame = 0;
    }

    // A clip without a ready motion cannot pose the model, so playback starts from the next one that can.
    if (!this.isPlayable(this.clip)) {
      this.clipIndex = this.findPlayable(this.clipIndex, 1) ?? this.clipIndex;
      this.frame = 0;
    }

    this.isPlaying = true;

    this.startTicker();
  }

  @BoundAction()
  public pause(): void {
    this.stopTicker();

    this.isPlaying = false;
  }

  /**
   * Sets the playback rate, restarting a running ticker so it applies at once.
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
  public toggleLoop(): void {
    this.isLooping = !this.isLooping;
  }

  /**
   * Drops the track and its cached motions. The playback rate and the loop toggle are kept.
   */
  @BoundAction()
  public clear(): void {
    this.motionCache.clear();

    this.stopTicker();

    this.isPlaying = false;
    this.clipIndex = 0;
    this.frame = 0;
    this.clips = [];
  }

  /**
   * Returns whether a clip has frames to pose the model with.
   *
   * @param clip - Clip to check, or null.
   */
  public isPlayable(clip: Nullable<ISequenceClip>): boolean {
    const motion: Optional<ISequenceMotion> = clip ? this.motions.get(clip.motion) : undefined;

    return motion?.state === ESequenceMotionState.READY && (motion?.bake?.frameCount ?? 0) > 0;
  }

  /**
   * Keeps playback on a clip after the track around it changed.
   *
   * @param id - Id of the clip to stay on, or null to keep the position in the track.
   */
  private follow(id: Nullable<string>): void {
    const at: number = id === null ? this.clipIndex : this.clips.findIndex((clip: ISequenceClip) => clip.id === id);

    this.clipIndex = clamp(at < 0 ? this.clipIndex : at, 0, Math.max(0, this.clips.length - 1));
    this.frame = clamp(this.frame, 0, Math.max(0, this.frameCount - 1));

    if (!this.clips.length) {
      this.pause();
    }
  }

  /**
   * Returns whether playback is on the last frame of the last playable clip.
   */
  private isFinished(): boolean {
    return this.frame >= this.frameCount - 1 && this.findPlayable(this.clipIndex + 1, 1) === null;
  }

  /**
   * Finds the nearest playable clip in one direction.
   *
   * @param from - Index to start from, inclusive.
   * @param step - Direction of the search: 1 towards the end, -1 towards the start.
   * @returns Index of the clip, or null when there is none that way.
   */
  private findPlayable(from: number, step: number): Nullable<number> {
    for (let at: number = from; at >= 0 && at < this.clips.length; at += step) {
      if (this.isPlayable(this.clips[at])) {
        return at;
      }
    }

    return null;
  }

  /**
   * Advances playback by one frame, cutting to the next playable clip at the end of a clip.
   *
   * At the end of the track it returns to the first playable clip, or pauses when looping is off.
   */
  @BoundAction()
  private advance(): void {
    if (this.frame < this.frameCount - 1) {
      this.frame += 1;

      return;
    }

    const next: Nullable<number> = this.findPlayable(this.clipIndex + 1, 1);

    if (next !== null) {
      this.clipIndex = next;
      this.frame = 0;

      return;
    }

    if (!this.isLooping) {
      return this.pause();
    }

    this.clipIndex = this.findPlayable(0, 1) ?? this.clipIndex;
    this.frame = 0;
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
