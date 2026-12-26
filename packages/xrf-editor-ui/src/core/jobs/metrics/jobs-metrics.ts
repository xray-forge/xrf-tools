import { JobProgress, ProgressScope } from "@xrf/ipc/types/xrf-job";
import { Maybe, Nullable, Optional } from "@xrf/types";

import { IJobPhase, IJobProfile } from "./jobs-metrics.types";

/**
 * Number of profiles kept, matching the backend's `RETAINED_JOBS`.
 */
const RETAINED_PROFILES: number = 20;

/**
 * Profile that is still being recorded.
 */
interface IJobProfileState extends IJobProfile {
  /** Phase of the last report, which the next slice of time belongs to. */
  activePhase: Nullable<IJobPhase>;
  /** Run duration at the last report, in milliseconds. */
  lastDuration: number;
  /** Count of the innermost scope at the last report. */
  lastCompleted: number;
  /** Milliseconds since a report last showed progress. */
  stalledFor: number;
}

/**
 * Records a timing profile of each job this window watches.
 */
export class JobProfileRecorder {
  /**
   * Copies a profile for a reader, without the recorder's bookkeeping.
   *
   * @param state - Profile being recorded.
   * @returns The copy.
   */
  private static toProfile(state: IJobProfileState): IJobProfile {
    return {
      id: state.id,
      kind: state.kind,
      isPartial: state.isPartial,
      isFinished: state.isFinished,
      samples: state.samples,
      duration: state.duration,
      phases: state.phases.map((it: IJobPhase) => ({ ...it })),
      peakRate: state.peakRate,
      peakUnit: state.peakUnit,
      longestStall: state.longestStall,
    };
  }

  private readonly profiles: Map<string, IJobProfileState> = new Map();

  /**
   * Starts profiling a run.
   *
   * @param id - Job id.
   * @param kind - Kind of work.
   * @param isPartial - Whether this window joined a run already in progress.
   */
  public begin(id: string, kind: string, isPartial: boolean = false): void {
    this.profiles.set(id, {
      id,
      kind,
      isPartial,
      isFinished: false,
      samples: 0,
      duration: 0,
      phases: [],
      peakRate: 0,
      peakUnit: null,
      longestStall: 0,
      activePhase: null,
      lastDuration: 0,
      lastCompleted: 0,
      stalledFor: 0,
    });

    this.forgetBeyondLimit();
  }

  /**
   * Adds one progress report to a job's profile, or does nothing for a job that was not begun.
   *
   * @param id - Job the report belongs to.
   * @param progress - Report from the job's channel.
   */
  public sample(id: string, progress: JobProgress): void {
    const state: Optional<IJobProfileState> = this.profiles.get(id);

    if (!state) {
      return;
    }

    const leaf: Maybe<ProgressScope> = progress.scopes[progress.scopes.length - 1];

    state.samples += 1;
    state.duration = progress.duration;

    // The first report closes no slice: there is nothing before it to attribute the time to.
    if (state.activePhase && progress.duration > state.lastDuration) {
      this.accrue(state, progress.duration - state.lastDuration, leaf);
    }

    state.lastDuration = progress.duration;

    if (leaf) {
      state.activePhase = this.phaseOf(state, leaf);
      state.lastCompleted = leaf.completed;
    }
  }

  /**
   * Marks a run as ended.
   *
   * @param id - Job that settled.
   */
  public finish(id: string): void {
    const state: Optional<IJobProfileState> = this.profiles.get(id);

    if (state) {
      state.isFinished = true;
    }
  }

  /**
   * Reads the profile of a job.
   *
   * @param id - Job to read.
   * @returns A copy of its profile, or null for a job this window never watched.
   */
  public read(id: string): Nullable<IJobProfile> {
    const state: Optional<IJobProfileState> = this.profiles.get(id);

    return state ? JobProfileRecorder.toProfile(state) : null;
  }

  /**
   * Forgets every profile.
   */
  public reset(): void {
    this.profiles.clear();
  }

  /**
   * Adds one slice of time to the phase that was running through it.
   *
   * @param state - Profile being recorded.
   * @param elapsed - Milliseconds since the previous report.
   * @param leaf - Innermost scope of this report, when it has one.
   */
  private accrue(state: IJobProfileState, elapsed: number, leaf: Maybe<ProgressScope>): void {
    const phase: IJobPhase = state.activePhase as IJobPhase;

    phase.duration += elapsed;

    // A counter that restarted belongs to a phase that changed, and a negative delta is not progress.
    const isSamePhase: boolean = Boolean(leaf) && leaf?.id === phase.id;
    const completed: number = isSamePhase ? Math.max(0, (leaf?.completed ?? 0) - state.lastCompleted) : 0;

    phase.completed += completed;

    if (completed > 0) {
      const rate: number = (completed / elapsed) * 1000;

      if (rate > state.peakRate) {
        state.peakRate = rate;
        state.peakUnit = phase.unit;
      }

      state.stalledFor = 0;
    } else {
      state.stalledFor += elapsed;
      state.longestStall = Math.max(state.longestStall, state.stalledFor);
    }
  }

  /**
   * Finds the phase of a scope, starting it on its first report.
   *
   * @param state - Profile being recorded.
   * @param leaf - Innermost scope of the current report.
   * @returns The scope's phase.
   */
  private phaseOf(state: IJobProfileState, leaf: ProgressScope): IJobPhase {
    const known: Optional<IJobPhase> = state.phases.find((it: IJobPhase) => it.id === leaf.id);

    if (known) {
      return known;
    }

    const phase: IJobPhase = {
      id: leaf.id,
      duration: 0,
      completed: 0,
      unit: leaf.unit,
    };

    state.phases.push(phase);

    return phase;
  }

  /**
   * Drops the oldest profiles past the number kept.
   */
  private forgetBeyondLimit(): void {
    while (this.profiles.size > RETAINED_PROFILES) {
      const oldest: Optional<string> = this.profiles.keys().next().value;

      if (oldest === undefined) {
        return;
      }

      this.profiles.delete(oldest);
    }
  }
}

/**
 * Job profiles of this window, fed by the jobs service.
 */
export const JOB_PROFILES: JobProfileRecorder = new JobProfileRecorder();
