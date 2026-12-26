import { EventBus, EventUnsubscribe, inject, WireEvent } from "@wirestate/core";
import { BoundAction, Computed, makeObservable, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError, XrfApplicationError } from "@xrf/errors";
import { call, TFlow } from "@xrf/flow";
import { IScopedSession, SessionScopeService } from "@xrf/ipc/session";
import { JobKind } from "@xrf/ipc/types/xrf-editor-core";
import { Logger } from "@xrf/logging";
import { Nullable, Optional } from "@xrf/types";

import { JobsService } from "@/core/jobs/services/jobs.service";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";

import { IJobDescriptor, IJobRun, IJobSettledPayload, IJobState, JOB_SETTLED_EVENT } from "./jobs-types";

/**
 * Options of a job operation.
 */
export interface IJobOperationOptions<T> {
  /** Job kinds it starts, and whose outcomes it shows even when it did not await them. */
  kinds: ReadonlyArray<JobKind>;
  /**
   * Called after an outcome this operation did not await is shown, as after a reload or navigation.
   *
   * @param result - Retained answer, or null when the backend kept none.
   */
  adopted?: (result: Nullable<T>) => void;
}

/**
 * Command state of one tool, including a run rediscovered after a reload.
 *
 * The owner delegates with `yield*` inside its flow. A run is ignored while a job of the same kinds is in flight.
 * Outcomes it did not await are shown as `JobsService` announces them, until the tool's scope is released.
 */
export class JobOperation<T> implements IScopedSession {
  @Observable()
  private state: AsyncState<T> = AsyncState.idle<T>();

  @Observable()
  private jobId: Nullable<string> = null;

  private unsubscribe: Nullable<EventUnsubscribe> = null;

  /**
   * @param log - The owning service's logger.
   * @param options - The kinds it runs and what to tell the owner.
   * @param jobsService - Runs the jobs and lists the running ones.
   * @param scopeService - The tool's scope, whose release stops the following.
   * @param eventBus - The bus settled jobs are announced on.
   */
  public constructor(
    private readonly log: Logger,
    private readonly options: IJobOperationOptions<T>,
    private readonly jobsService: JobsService = inject(JobsService),
    scopeService: SessionScopeService = inject(SessionScopeService),
    eventBus: EventBus = inject(EventBus)
  ) {
    scopeService.register(this);

    // Composed state is not activated by the container's observable plugin; it binds the handler subscribed below.
    makeObservable(this);

    this.unsubscribe = eventBus.subscribe(JOB_SETTLED_EVENT, this.onJobSettled);
  }

  @Computed()
  public get job(): Nullable<IJobState> {
    if (this.jobId) {
      return this.jobsService.getJob(this.jobId);
    }

    for (const kind of this.options.kinds) {
      const job: Nullable<IJobState> = this.jobsService.getJobOfKind(kind);

      if (job) {
        return job;
      }
    }

    return null;
  }

  @Computed()
  public get isRunning(): boolean {
    return this.state.isLoading || this.job !== null;
  }

  @Computed()
  public get result(): Nullable<T> {
    return this.state.value;
  }

  @Computed()
  public get error(): Nullable<string> {
    return this.state.error?.message ?? null;
  }

  /**
   * Clears the displayed outcome without cancelling work in progress.
   */
  @BoundAction()
  public reset(): void {
    this.state = this.state.isLoading ? this.state.asLoading(null) : this.state.asIdle();
  }

  /**
   * Clears a reported failure, keeping its result and any active run.
   */
  @BoundAction()
  public clearError(): void {
    if (this.state.isFailed) {
      this.state = this.state.asIdle(this.state.value);
    }
  }

  /**
   * Requests cooperative cancellation; the run still answers with its partial result.
   */
  @BoundAction()
  public cancel(): void {
    const job: Nullable<IJobState> = this.job;

    if (job) {
      this.jobsService.cancel(job.id);
    }
  }

  /**
   * Runs a job inside the owner's flow, so a superseded or deactivated owner never publishes a late answer.
   *
   * @param descriptor - What to run.
   * @returns How the run ended, or null when a job of its kinds was already in flight and nothing started.
   */
  public *run(descriptor: IJobDescriptor<T>): TFlow<Nullable<TCommandCompletion<T>>> {
    if (this.isRunning) {
      this.log.info("Ignoring a run while one is in flight:", descriptor.kind);

      return null;
    }

    this.state = this.state.asLoading(null);

    try {
      const run: IJobRun<T> = this.jobsService.run(descriptor);

      this.jobId = run.id;

      const result: T = yield* call(run.promise);

      this.state = this.state.asReady(result);

      return { result, error: null };
    } catch (caught: unknown) {
      const error: Error = transformError(caught);

      if (this.jobId === null) {
        this.log.error("Failed to start job:", descriptor.kind, error);
      }

      this.state = this.state.asFailed(error, null);

      return { result: null, error };
    } finally {
      // Abandoning the owner stops publication, not the backend job or its terminal notification.
      if (this.state.isLoading) {
        this.state = this.state.asIdle();
      }

      this.jobId = null;
    }
  }

  /**
   * Stops following settled jobs as the tool is left.
   */
  public retire(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
  }

  /**
   * Shows an outcome of this operation's kinds that it did not await.
   *
   * @param event - The settled job the jobs service announced.
   */
  @BoundAction()
  private onJobSettled(event: WireEvent<IJobSettledPayload>): void {
    const settled: Optional<IJobSettledPayload> = event.payload;

    if (!settled || !this.options.kinds.some((kind) => kind === settled.kind) || this.jobId !== null) {
      return;
    }

    // The owner pairs these kinds with T from the generated binding. Retained backend results use that same shape.
    const result: Nullable<T> = (settled.result as Nullable<T>) ?? null;

    this.state =
      settled.error === null
        ? this.state.asReady(result)
        : this.state.asFailed(new XrfApplicationError(settled.error), result);

    this.options.adopted?.(result);
  }
}
