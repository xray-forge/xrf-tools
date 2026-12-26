import { Channel } from "@tauri-apps/api/core";
import { EventBus, inject, Injectable, OnDeprovision, OnProvision, ProvisionId } from "@wirestate/core";
import { BoundAction, comparer, flowResult, Observable, reaction } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { all, call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { jobsCommands } from "@xrf/ipc/commands/jobs";
import { JobDescription, JobKind } from "@xrf/ipc/types/xrf-editor-core";
import { EJobOutcome, JobOutcome, JobProgress } from "@xrf/ipc/types/xrf-job";
import { Logger, Timer } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { describeAdoptedOutcome } from "@/core/jobs/lib/describe-adopted-outcome";
import { findJobKind, IJobKindDescriptor } from "@/core/jobs/lib/job-kinds";
import {
  IJobDescriptor,
  IJobNotice,
  IJobOutcome,
  IJobRun,
  IJobSettledPayload,
  IJobState,
  JOB_SETTLED_EVENT,
} from "@/core/jobs/lib/jobs-types";
import { JOB_PROFILES } from "@/core/jobs/metrics";
import { emitNotification } from "@/core/notifications/lib";
import { PolledCommand } from "@/core/operations/lib/polled-command";

/**
 * Starts, adopts and tracks backend jobs, and polls the backend's listing while something watches it.
 */
@Injectable()
export class JobsService {
  /** Interval between listing polls, in milliseconds. */
  private static readonly LISTING_POLL_INTERVAL: number = 1000;

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Jobs currently running, in the order they were started. */
  @Observable()
  public jobs: Array<IJobState> = [];

  /**
   * Every job the backend is running and the last few it finished, from any window; a failed read keeps the last
   * answer.
   */
  public readonly listing: PolledCommand<Array<JobDescription>> = new PolledCommand(this.log, {
    read: () => jobsCommands.list(),
    interval: JobsService.LISTING_POLL_INTERVAL,
    // Every answer is a new array; one describing the same jobs re-renders nothing.
    equals: comparer.structural,
  });

  /** Stops following adopted jobs through the listing; set only while there is one to follow. */
  private unfollowAdopted: Nullable<() => void> = null;

  /** Adopted jobs that report to a channel of this window. */
  private attached: Set<string> = new Set();

  public constructor(private readonly eventBus: EventBus = inject(EventBus)) {}

  /**
   * Adopts the jobs the backend is still running, as after a window reload.
   */
  @OnProvision()
  public async onProvision(provisionId: ProvisionId): Promise<void> {
    this.log.info("Provisioning:", provisionId);

    await flowResult(this.adoptRunningJobs());
  }

  @OnDeprovision()
  public onDeprovision(provisionId: ProvisionId): void {
    this.log.info("Deprovisioning:", provisionId);

    // An adoption landing after this would start a timer nothing stops.
    cancelFlow(this, "jobs");
    this.stopFollowingAdopted();
  }

  /**
   * Starts a job and tracks it.
   *
   * The job is listed before its command is sent. Its id is never reused, so a late cancel cannot reach another run.
   *
   * @param descriptor - What to run, and how to describe its outcome.
   * @returns The job's id, and the promise of its answer.
   */
  public run<T>(descriptor: IJobDescriptor<T>): IJobRun<T> {
    const id: string = crypto.randomUUID();
    const progress: Channel<JobProgress> = new Channel<JobProgress>();
    const timer: Timer = new Timer();

    progress.onmessage = (message: JobProgress): void => this.onProgress(id, message);

    this.onStarted(id, descriptor.kind);

    this.log.info("Starting job:", descriptor.kind, id);

    const promise: Promise<T> = descriptor.invoke(id, progress).then(
      (result: T): T => {
        this.onSettled(id, descriptor, result, null, timer.elapsed());

        return result;
      },
      (error: unknown): never => {
        this.onSettled(id, descriptor, null, transformError(error), timer.elapsed());

        throw error;
      }
    );

    return { id, promise };
  }

  /**
   * Asks a running job to stop.
   *
   * The job keeps reporting until it stops, at a boundary it chooses.
   *
   * @param id - Job to stop.
   */
  @BoundAction()
  public cancel(id: string): void {
    this.log.info("Cancelling job:", id);

    this.jobs = this.jobs.map((job: IJobState) => (job.id === id ? { ...job, isCancelRequested: true } : job));

    void jobsCommands.cancel(id).catch((error: unknown) => {
      // The job may have ended before the request arrived; its own answer reports the outcome.
      this.log.info("Cancel did not reach a running job:", id, error);
    });
  }

  /**
   * Finds a running job of one kind, so a rebuilt tool can re-attach to its run.
   *
   * @param kind - Kind of work to look for.
   * @returns The running job of that kind, or null.
   */
  public getJobOfKind(kind: JobKind): Nullable<IJobState> {
    return this.jobs.find((job: IJobState) => job.kind === kind) ?? null;
  }

  /**
   * Finds a running job by id.
   *
   * @param id - Job to look for.
   * @returns The running job, or null once it has settled.
   */
  public getJob(id: string): Nullable<IJobState> {
    return this.jobs.find((job: IJobState) => job.id === id) ?? null;
  }

  @BoundAction()
  private onStarted(id: string, kind: string): void {
    // No request: the tool that started the job has its own arguments.
    JOB_PROFILES.begin(id, kind);

    this.jobs = [...this.jobs, { id, kind, progress: null, request: null, isCancelRequested: false, isAdopted: false }];
  }

  /**
   * Adopts the jobs the backend is already running, or none when its listing cannot be read.
   */
  @LatestFlow("jobs")
  private *adoptRunningJobs(): TFlow {
    const listed: Nullable<Array<JobDescription>> = yield* call(this.listJobs());

    if (!listed) {
      return;
    }

    const running: Array<JobDescription> = listed.filter((job: JobDescription) => job.outcome === null);

    if (!running.length) {
      return;
    }

    this.log.info("Adopting jobs already running:", running.length);

    this.onAdopted(running);

    // Awaited, so provisioning ends with the jobs attached, and a superseded provision stops here.
    yield* all(running.map((job: JobDescription) => this.attachTo(job.id)));

    this.startFollowingAdopted();
  }

  /**
   * Points a running job's progress at a channel of this window, since the page that started it is gone.
   *
   * On failure the job stays adopted and is followed through the listing.
   *
   * @param id - Job to watch.
   */
  private async attachTo(id: string): Promise<void> {
    if (this.attached.has(id)) {
      return;
    }

    const progress: Channel<JobProgress> = new Channel<JobProgress>();

    progress.onmessage = (message: JobProgress): void => this.onProgress(id, message);

    try {
      if (await jobsCommands.attach(id, progress)) {
        this.attached.add(id);
      }
    } catch (error: unknown) {
      this.log.error("Could not watch an adopted job:", id, error);
    }
  }

  /**
   * Updates the adopted jobs from a backend listing, and settles the ones that ended.
   *
   * @param listed - Every job the backend describes.
   */
  @BoundAction()
  private followAdopted(listed: Array<JobDescription>): void {
    const byId: Map<string, JobDescription> = new Map(listed.map((job: JobDescription) => [job.id, job]));

    for (const job of this.jobs.filter((it: IJobState) => it.isAdopted)) {
      const described: Maybe<JobDescription> = byId.get(job.id);

      // It ended and left the retained listing, so its outcome is unknown.
      if (!described) {
        this.onAdoptedSettled(job, null, null, null);

        continue;
      }

      if (described.outcome) {
        this.onAdoptedSettled(job, described.outcome, described.error, described.result);

        continue;
      }

      // An attached job gets its own snapshots, and a lagging listing would move its bar backwards.
      if (!this.attached.has(job.id)) {
        this.onProgress(job.id, described.progress);
      }
    }

    if (!this.jobs.some((job: IJobState) => job.isAdopted)) {
      this.stopFollowingAdopted();
    }
  }

  /**
   * Reads the backend's listing.
   *
   * @returns Every job the backend describes, or null when the listing could not be read.
   */
  private async listJobs(): Promise<Nullable<Array<JobDescription>>> {
    try {
      const listed: Array<JobDescription> = await jobsCommands.list();

      return Array.isArray(listed) ? listed : null;
    } catch (error: unknown) {
      this.log.error("Could not read running jobs:", error);

      return null;
    }
  }

  /**
   * Follows the adopted jobs through the listing, sharing its poll with an open Jobs panel.
   */
  private startFollowingAdopted(): void {
    // A second follower would settle every adopted job twice.
    if (this.unfollowAdopted) {
      return;
    }

    // Fired at once too: a listing read earlier may already hold the ends, and an equal one read next triggers nothing.
    const stopReacting: () => void = reaction(
      () => this.listing.value,
      (listed: Nullable<Array<JobDescription>>) => {
        if (listed) {
          this.followAdopted(listed);
        }
      },
      { fireImmediately: true }
    );
    const stopWatching: () => void = this.listing.watch();

    this.unfollowAdopted = () => {
      stopReacting();
      stopWatching();
    };
  }

  private stopFollowingAdopted(): void {
    const unfollow: Nullable<() => void> = this.unfollowAdopted;

    this.unfollowAdopted = null;
    unfollow?.();
  }

  @BoundAction()
  private onAdopted(running: Array<JobDescription>): void {
    // Strict mode can provision the same service twice, and a job already known must not be listed again.
    const known: Set<string> = new Set(this.jobs.map((job: IJobState) => job.id));

    // Partial, since progress before the reload went to a page that is gone.
    for (const job of running) {
      if (!known.has(job.id)) {
        JOB_PROFILES.begin(job.id, job.kind, true);
      }
    }

    this.jobs = [
      ...this.jobs,
      ...running
        .filter((job: JobDescription) => !known.has(job.id))
        .map((job: JobDescription) => ({
          id: job.id,
          kind: job.kind,
          progress: job.progress,
          request: job.request,
          isCancelRequested: job.isCancelRequested,
          isAdopted: true,
        })),
    ];
  }

  /**
   * Settles an adopted job with the outcome the backend retained, since its command answered a page that is gone.
   */
  @BoundAction()
  private onAdoptedSettled(
    job: IJobState,
    outcome: Nullable<JobOutcome>,
    error: Nullable<string>,
    result: unknown
  ): void {
    this.publishSettlement(
      { id: job.id, kind: job.kind, outcome, error, result },
      describeAdoptedOutcome(job, outcome, error)
    );
  }

  @BoundAction()
  private onProgress(id: string, progress: Nullable<JobProgress>): void {
    // Sampled even when the job is no longer listed: a late snapshot still describes the run.
    if (progress) {
      JOB_PROFILES.sample(id, progress);
    }

    // A snapshot that arrives after its job settled updates nothing.
    this.jobs = this.jobs.map((job: IJobState) => (job.id === id ? { ...job, progress } : job));
  }

  /**
   * Settles a job this window started.
   *
   * The service raises the notification because the tool's container may already be gone.
   */
  @BoundAction()
  private onSettled<T>(
    id: string,
    descriptor: IJobDescriptor<T>,
    result: Nullable<T>,
    error: Nullable<Error>,
    duration: number
  ): void {
    const job: Nullable<IJobState> = this.getJob(id);

    const outcome: IJobOutcome<T> = { isCancelRequested: Boolean(job?.isCancelRequested), result, error };
    let settledOutcome: Nullable<JobOutcome> = error ? EJobOutcome.FAILED : null;

    // The shared outcome marker records accepted cancellation; requesting cancellation alone proves nothing.
    if (
      !error &&
      typeof result === "object" &&
      result !== null &&
      "outcome" in result &&
      (result.outcome === EJobOutcome.COMPLETED || result.outcome === EJobOutcome.CANCELLED)
    ) {
      settledOutcome = result.outcome;
    }

    this.publishSettlement(
      { id, kind: descriptor.kind, outcome: settledOutcome, error: error?.message ?? null, result },
      descriptor.describe(outcome),
      duration,
      error
    );
  }

  /**
   * Removes a finished job, then announces its outcome to the user and to its tool.
   *
   * @param settled - Outcome from the command or the backend's retained listing.
   * @param notice - Notification describing the outcome.
   * @param duration - Elapsed milliseconds, or null for an adopted job.
   * @param error - Original local error, kept for its stack.
   */
  @BoundAction()
  private publishSettlement(
    settled: IJobSettledPayload,
    notice: IJobNotice,
    duration: Nullable<number> = null,
    error: Nullable<Error> = null
  ): void {
    const summary = {
      id: settled.id,
      kind: settled.kind,
      outcome: settled.outcome ?? "unknown",
      duration: duration === null ? null : formatDuration(duration),
    };

    if (settled.error !== null || settled.outcome === EJobOutcome.FAILED) {
      this.log.error("Job settled:", summary, error ?? settled.error);
    } else {
      this.log.info("Job settled:", summary);
    }

    JOB_PROFILES.finish(settled.id);

    this.jobs = this.jobs.filter((job: IJobState) => job.id !== settled.id);
    this.attached.delete(settled.id);

    this.announce(settled.kind, notice);
    this.eventBus.emit<IJobSettledPayload>(JOB_SETTLED_EVENT, settled);
  }

  /**
   * Notifies the user of an outcome, credited to the tool that owns the kind.
   *
   * @param kind - Kind of work.
   * @param notice - Notification to raise.
   */
  private announce(kind: string, notice: IJobNotice): void {
    const described: Nullable<IJobKindDescriptor> = findJobKind(kind);

    // A kind this build does not know is credited by its own name.
    emitNotification(this.eventBus, { ...notice, source: described?.source ?? kind });
  }
}
