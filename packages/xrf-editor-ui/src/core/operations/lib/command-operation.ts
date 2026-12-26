import { BoundAction, Computed, makeObservable, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { TFlow } from "@xrf/flow";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { CommandReporter, ICommandReport, TCommandCompletion } from "@/core/operations/lib/command-reporter";

/**
 * State of a native command that is not a job: its last answer, whether it runs, and its error.
 *
 * The owner runs it with `yield*` inside its own flow, which decides what supersedes a run. The previous answer stays
 * during a run and after a failed one. Runs are reported through a {@link CommandReporter}; `JobOperation` is the
 * counterpart for jobs.
 */
export class CommandOperation<T> {
  @Observable()
  private answer: AsyncState<T> = AsyncState.idle<T>();

  /**
   * @param log - Logger of the owning service.
   * @param reporter - Reporter of each run; by default built from the container's event bus and tool.
   */
  public constructor(
    log: Logger,
    private readonly reporter: CommandReporter = new CommandReporter(log)
  ) {
    // The container's observable plugin does not activate objects a service creates itself.
    makeObservable(this);
  }

  /**
   * Loading state of the command, with its last answer.
   */
  @Computed()
  public get state(): AsyncState<T> {
    return this.answer;
  }

  @Computed()
  public get value(): Nullable<T> {
    return this.answer.value;
  }

  @Computed()
  public get isLoading(): boolean {
    return this.answer.isLoading;
  }

  @Computed()
  public get error(): Nullable<Error> {
    return this.answer.error;
  }

  /**
   * Clears the last outcome; a run in progress is left alone.
   */
  @BoundAction()
  public reset(): void {
    if (!this.answer.isLoading) {
      this.answer = this.answer.asIdle();
    }
  }

  /**
   * Runs the command inside the owner's flow, so a superseded or deactivated owner never publishes a late answer.
   */
  public *run(report: ICommandReport<T>): TFlow<TCommandCompletion<T>> {
    this.answer = this.answer.asLoading();

    try {
      const completion: TCommandCompletion<T> = yield* this.reporter.run(report);

      this.answer =
        completion.error === null ? this.answer.asReady(completion.result) : this.answer.asFailed(completion.error);

      return completion;
    } finally {
      // A cancelled run gave no answer, so the state before it returns.
      if (this.answer.isLoading) {
        this.answer = this.answer.asIdle(this.answer.value);
      }
    }
  }
}
