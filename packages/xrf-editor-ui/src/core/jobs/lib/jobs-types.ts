import { Channel } from "@tauri-apps/api/core";
import { EventType } from "@wirestate/core";
import { JobKind } from "@xrf/ipc/types/xrf-editor-core";
import { JobOutcome, JobProgress } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { INotificationPayload } from "@/core/notifications/lib";

/**
 * Notice about a job that ended, without its source, which `JOB_KINDS` gives by kind.
 */
export type IJobNotice = Omit<INotificationPayload, "source">;

/**
 * Outcome of a job, as the tool that started it sees it.
 *
 * It says whether cancelling was requested, not whether the run was cut short; only the result can tell.
 */
export interface IJobOutcome<T> {
  /** Whether cancelling was requested, whatever the run then answered. */
  isCancelRequested: boolean;
  /** Answer of the command, or null when it failed. */
  result: Nullable<T>;
  /** Failure reason, or null when it succeeded. */
  error: Nullable<Error>;
}

/**
 * Work a tool asks the jobs service to run.
 */
export interface IJobDescriptor<T> {
  /** Kind of work, by which a tool also finds its run again after its view is rebuilt. */
  kind: JobKind;
  /**
   * Sends the command, with the id and progress channel the jobs service created for it.
   */
  invoke: (id: string, progress: Channel<JobProgress>) => Promise<T>;
  /**
   * Describes the outcome for the notification centre.
   *
   * Must be pure and never touch the tool's state: the tool's container may already be gone.
   */
  describe: (outcome: IJobOutcome<T>) => IJobNotice;
}

/**
 * A job the frontend is watching.
 */
export interface IJobState {
  id: string;
  kind: string;
  /** Last snapshot from the backend, or null before the first arrives. */
  progress: Nullable<JobProgress>;
  /**
   * Arguments of an adopted job, as the backend retained them; null for a job this window started.
   *
   * Untyped, since only the tool that owns the kind knows the shape.
   */
  request: unknown;
  /** Whether cancelling was requested; the run stops later, at a boundary it chooses. */
  isCancelRequested: boolean;
  /**
   * Whether this window found the job already running rather than starting it.
   *
   * An adopted job never gives a typed result here, since its command answered the page that was reloaded.
   */
  isAdopted: boolean;
}

/**
 * Started job: its id, and the promise of its answer.
 */
export interface IJobRun<T> {
  id: string;
  promise: Promise<T>;
}

/**
 * Event announcing that a started or adopted job settled.
 *
 * Every `JobOperation` follows it for its own kinds, so a tool reopened after navigation or a reload still gets the
 * result.
 */
export const JOB_SETTLED_EVENT: EventType = Symbol("@/jobs/settled");

/**
 * Settled job, as `JOB_SETTLED_EVENT` carries it.
 */
export interface IJobSettledPayload {
  id: string;
  /** Kind of work, by which a tool recognises its own run. */
  kind: string;
  /** Outcome, or null when neither the result nor the retained listing gives one. */
  outcome: Nullable<JobOutcome>;
  /** Failure reason, or null when none was reported. */
  error: Nullable<string>;
  /**
   * Answer of the command, direct or from the backend's retained listing.
   *
   * Untyped, since only the tool that owns the kind knows the shape.
   */
  result: unknown;
}
