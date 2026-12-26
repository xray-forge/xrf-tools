import { EventBus, EventUnsubscribe, inject, WireEvent } from "@wirestate/core";
import { BoundAction, Computed, makeObservable, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { cancelFlows, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import {
  IScopedSession,
  isOlderSessionAnswer,
  isSessionMovedPast,
  Session,
  SESSION_CHANGE_EVENT,
  SessionScopeService,
} from "@xrf/ipc/session";
import { ESessionRootChange, SessionChange, SessionRestore } from "@xrf/ipc/types/xrf-editor-core";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { assertExhaustive, Maybe, Nullable } from "@xrf/types";

import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";

/**
 * Request to open a root: its label for log lines and failures, and the command that opens it under a new session id.
 */
export interface ISessionRootOpening<T> {
  label: string;
  command: (sessionId: SessionId) => Promise<SessionSnapshot<T>>;
}

/**
 * Options for following the backend's changes to the held session.
 */
export interface ISessionRootFollow<T> {
  /** Reads the held session again after a change derives it anew: the domain's `restore` command. */
  reread: (tool: string) => Promise<SessionRestore<T>>;
  /** Title of the warning shown when the backend cannot apply a change; omitted when a view shows the state itself. */
  staleNotice?: string;
  /** Called with every change to the held session, including those received while it opened. */
  heard?: (change: SessionChange) => void;
  /** Called after the held root is read again, so the owner can refresh reads that depend on it. */
  refreshed?: (snapshot: SessionSnapshot<T>) => void;
}

/**
 * Options of a session root: its name, commands and lifecycle hooks.
 */
export interface ISessionRootOptions<T> {
  /** Name of the root in log lines and notifications, such as `exports project`. */
  subject: string;
  /** Closes sessions: the domain's generated `close` command. */
  close: (sessionIds: Array<SessionId>) => Promise<unknown>;
  /** Reads what the tool still holds after a reload: the domain's `restore` command; absent when it has none. */
  restore?: (tool: string) => Promise<SessionRestore<T>>;
  /** Following of the backend's changes to the held session, for a root that edits can change. */
  follow?: ISessionRootFollow<T>;
  /**
   * Whether a failure clears the held root instead of keeping it, for a view that must never show a root it left.
   *
   * A failed open then also closes the previous root. After a failed close the session stays owned, so the next close
   * releases it.
   */
  isLetGoOnFailure?: boolean;
  /**
   * Reads what must be ready before the root is shown, such as a level's start position, in the flow that opened it.
   */
  adopting?: (snapshot: SessionSnapshot<T>) => TFlow;
  /**
   * Reads what the view needs beside the root, such as a listing, in the flow that adopted it.
   *
   * Superseding that flow cancels the read too. It returns nothing when it only clears the previous root's reads.
   */
  adopted?: (snapshot: SessionSnapshot<T>) => TFlow | void;
}

/**
 * Root session a tool holds open, one at a time, with its snapshot and lifecycle.
 *
 * `SessionPartResource` reads the parts of the root.
 */
export class SessionRootResource<T> implements IScopedSession {
  /**
   * Whether the restore has finished, even cancelled or failed, or a root was opened since.
   *
   * It is set when a root is adopted, before the reads beside it, so the root shows without waiting for its listing.
   */
  @Observable()
  public isRestored: boolean = false;

  /** Whether a change made the held root out of date; it stays on screen until it is read again. */
  @Observable()
  public isStale: boolean = false;

  @Observable()
  private root: AsyncState<SessionSnapshot<T>> = AsyncState.idle<SessionSnapshot<T>>();

  private readonly session: Session;

  /**
   * Changes to sessions other than the held one, kept while an open or a restore runs.
   *
   * The new session's id is known only when its answer resumes the flow, so a change to it can arrive first. The ones
   * for the adopted session that are not older than it are applied then.
   */
  private heard: Nullable<Array<SessionChange>> = null;

  private unsubscribe: Nullable<EventUnsubscribe> = null;

  /**
   * @param log - Logger of the owning service.
   * @param options - Name, commands and lifecycle hooks of the root.
   * @param scopeService - Scope of the tool that holds the root.
   * @param eventBus - Event bus that carries session changes and notifications.
   * @param reporter - Reporter of each command; by default built from the event bus and the container's tool.
   */
  public constructor(
    private readonly log: Logger,
    private readonly options: ISessionRootOptions<T>,
    scopeService: SessionScopeService = inject(SessionScopeService),
    eventBus: EventBus = inject(EventBus),
    private readonly reporter: CommandReporter = new CommandReporter(log, eventBus)
  ) {
    this.session = new Session(options.close, scopeService);
    scopeService.register(this);

    // The container's observable plugin does not activate objects a service creates itself. This also binds the handler
    // subscribed below.
    makeObservable(this);

    if (options.follow) {
      this.unsubscribe = eventBus.subscribe(SESSION_CHANGE_EVENT, this.onSessionChange);
    }
  }

  /**
   * Loading state of the root, with its value but without its session.
   */
  @Computed()
  public get state(): AsyncState<T> {
    return this.root.map((snapshot: SessionSnapshot<T>) => snapshot.value);
  }

  /**
   * Last value read with its session and revision, or null while nothing is open.
   */
  @Computed()
  public get snapshot(): Nullable<SessionSnapshot<T>> {
    return this.root.value;
  }

  /**
   * Last value read, or null while nothing is open.
   */
  @Computed()
  public get value(): Nullable<T> {
    return this.root.value?.value ?? null;
  }

  /**
   * Id of the held session, or null while nothing is open.
   */
  @Computed()
  public get sessionId(): Nullable<SessionId> {
    return this.root.value?.sessionId ?? null;
  }

  @Computed()
  public get isLoading(): boolean {
    return this.root.isLoading;
  }

  /**
   * Error of the last open, refresh or restore, or null.
   */
  @Computed()
  public get error(): Nullable<Error> {
    return this.root.error;
  }

  /**
   * Restores what the tool still holds on the backend; joins an operation already under way, and does nothing while a
   * root is held.
   */
  @LeadingFlow("state")
  public *restore(): TFlow {
    const { restore } = this.options;

    try {
      if (this.root.value || !restore) {
        return;
      }

      this.heard = [];

      const completion: TCommandCompletion<SessionRestore<T>> = yield* this.readRestore(restore);

      // When the tool holds nothing the root stays as it is, and only `isRestored` changes.
      if (completion.error) {
        this.root = this.root.asFailed(completion.error);
      } else if (completion.result) {
        this.session.adopt(completion.result);

        yield* this.adoptRoot(completion.result);
      }
    } finally {
      this.heard = null;
      // This also runs on cancellation, or the tool would show its loader forever.
      this.isRestored = true;
    }
  }

  /**
   * Opens a root in place of the held one.
   *
   * A failure keeps the held root on screen, unless `isLetGoOnFailure` is set.
   *
   * @param label - Path or root being opened, for log lines and failures.
   * @param command - The domain's open command, which takes the new session id first, or an adapter for a request
   *   object.
   * @param args - Remaining arguments of the command.
   * @returns Whether the root opened.
   */
  @LatestFlow("state")
  public *open<Args extends Array<unknown>>(
    label: string,
    command: (sessionId: SessionId, ...args: Args) => Promise<SessionSnapshot<T>>,
    ...args: Args
  ): TFlow<boolean> {
    return yield* this.replace(
      `Open ${this.options.subject}`,
      `Could not open the ${this.options.subject}`,
      label,
      () => this.session.open(command, ...args)
    );
  }

  /**
   * Opens the held root again, joining an operation already under way; does nothing while nothing is open.
   *
   * @param label - Path or root being opened, for log lines and failures.
   * @param command - The domain's open command, as {@link open} takes it.
   * @param args - Remaining arguments of the command.
   * @returns Whether the root opened again.
   */
  @LeadingFlow("state")
  public *refresh<Args extends Array<unknown>>(
    label: string,
    command: (sessionId: SessionId, ...args: Args) => Promise<SessionSnapshot<T>>,
    ...args: Args
  ): TFlow<boolean> {
    if (!this.root.value) {
      return false;
    }

    return yield* this.replace(
      `Refresh ${this.options.subject}`,
      `Could not refresh the ${this.options.subject}`,
      label,
      () => this.session.open(command, ...args)
    );
  }

  /**
   * Closes the root.
   *
   * A failure keeps it on screen, unless `isLetGoOnFailure` is set.
   *
   * @returns Whether the backend closed the session.
   */
  @LatestFlow("state")
  public *close(): TFlow<boolean> {
    const held: AsyncState<SessionSnapshot<T>> = this.root;

    this.root = this.root.asLoading();

    const completion: TCommandCompletion<void> = yield* this.letGo();

    if (completion.error === null || this.options.isLetGoOnFailure) {
      this.root = this.root.asIdle();
      this.isStale = false;
    } else {
      // A close that superseded an open leaves the root in a loading state that nothing would finish.
      this.root = held.isLoading ? held.asReady() : held;
    }

    return completion.error === null;
  }

  /**
   * Shows a newer answer for the held session, such as the result of a save or a read after a change.
   *
   * An answer is dropped when it is older than the held one, belongs to another session, or arrives while an operation
   * runs.
   *
   * @param answer - Session as the backend now holds it.
   * @returns Whether the answer is shown.
   */
  @BoundAction()
  public accept(answer: SessionSnapshot<T>): boolean {
    const held: Nullable<SessionSnapshot<T>> = this.root.value;

    if (!held || this.root.isLoading || answer.sessionId !== held.sessionId || isOlderSessionAnswer(held, answer)) {
      return false;
    }

    this.root = this.root.asReady(answer);
    this.isStale = false;

    return true;
  }

  /**
   * Maps the held snapshot to another state, keeping its loading state and error.
   *
   * @param project - Called only while a root is held.
   */
  public mapSnapshot<U>(project: (snapshot: SessionSnapshot<T>) => U): AsyncState<U> {
    return this.root.map(project);
  }

  /**
   * Clears the root at once and closes its sessions in the background, for a teardown that cannot wait for a close.
   *
   * It cancels running operations. The resource stays usable, since the tool stays open.
   */
  @BoundAction()
  public release(): void {
    cancelFlows(this);
    this.session.release();
    this.forget();
  }

  /**
   * Cancels running operations and clears the root as the tool is left; releasing the scope closes the sessions.
   */
  @BoundAction()
  public retire(): void {
    cancelFlows(this);
    this.unsubscribe?.();
    this.unsubscribe = null;
    this.forget();
  }

  private forget(): void {
    this.root = this.root.asIdle();
    this.isStale = false;
    this.heard = null;
  }

  private *replace(
    name: string,
    failure: string,
    label: string,
    command: () => Promise<SessionSnapshot<T>>
  ): TFlow<boolean> {
    this.root = this.root.asLoading();
    this.heard = this.options.follow ? [] : null;

    try {
      const completion: TCommandCompletion<SessionSnapshot<T>> = yield* this.reporter.run({
        name,
        subject: label,
        command,
        failure,
      });

      if (completion.error) {
        if (this.options.isLetGoOnFailure && this.root.value) {
          yield* this.letGo();
        }

        this.root = this.root.asFailed(completion.error, this.options.isLetGoOnFailure ? null : this.root.value);

        return false;
      }

      yield* this.adoptRoot(completion.result);

      return true;
    } finally {
      this.heard = null;
      this.isRestored = true;
    }
  }

  /**
   * Closes the owned sessions; after a failure they stay owned for the next close.
   */
  private *letGo(): TFlow<TCommandCompletion<void>> {
    return yield* this.reporter.run({
      name: `Close ${this.options.subject}`,
      command: () => this.session.close(),
      failure: `Could not close the ${this.options.subject}`,
    });
  }

  /**
   * Makes an opened or restored session the held root.
   *
   * It applies the changes received while the session opened, then runs the owner's reads.
   */
  private *adoptRoot(snapshot: SessionSnapshot<T>): TFlow {
    if (this.options.adopting) {
      yield* this.options.adopting(snapshot);
    }

    const heard: Array<SessionChange> = (this.heard ?? []).filter(
      (change: SessionChange) => change.sessionId === snapshot.sessionId && !isOlderSessionAnswer(snapshot, change)
    );

    this.heard = null;
    this.root = this.root.asReady(snapshot);
    this.isStale = false;
    this.isRestored = true;

    for (const change of heard) {
      this.followChange(snapshot, change);
    }

    const reads: TFlow | void = this.options.adopted?.(snapshot);

    if (reads) {
      yield* reads;
    }
  }

  /** Reads what the tool still holds; a failure is reported as a warning. */
  private *readRestore<A>(restore: (tool: string) => Promise<A>): TFlow<TCommandCompletion<A>> {
    return yield* this.reporter.run({
      name: `Restore ${this.options.subject}`,
      command: () => restore(this.session.tool),
      failure: `Could not restore the open ${this.options.subject}`,
      failureSeverity: ENotificationSeverity.WARNING,
    });
  }

  /**
   * Applies a change to the held session, and keeps a change to another one while an open or a restore may adopt it.
   *
   * @param event - Change to any open session.
   */
  @BoundAction()
  private onSessionChange(event: WireEvent<SessionChange>): void {
    const change: Maybe<SessionChange> = event.payload;
    const held: Nullable<SessionSnapshot<T>> = this.root.value;

    if (!change) {
      return;
    }

    if (held && held.sessionId === change.sessionId) {
      this.followChange(held, change);
    } else {
      this.heard?.push(change);
    }
  }

  /**
   * Updates the held root after a change to its session.
   *
   * A root derived anew is read again if the change is newer. One the backend is deriving is marked stale, as is one it
   * could not derive, which also logs a warning and shows `staleNotice`.
   */
  @BoundAction()
  private followChange(held: SessionSnapshot<T>, change: SessionChange): void {
    this.options.follow?.heard?.(change);

    switch (change.root.kind) {
      case ESessionRootChange.KEPT:
        return;

      case ESessionRootChange.DERIVED:
        if (isSessionMovedPast(held, change)) {
          this.isStale = true;
          void this.reread();
        }

        return;

      case ESessionRootChange.DERIVING:
        this.isStale = true;

        return;

      case ESessionRootChange.STALE:
      case ESessionRootChange.FAILED:
        this.isStale = true;
        this.warnStale(change);

        return;

      default:
        return assertExhaustive(change.root);
    }
  }

  private warnStale(change: SessionChange): void {
    const title: Maybe<string> = this.options.follow?.staleNotice;

    this.log.warn(`The ${this.options.subject} was not read again:`, change.root);

    if (title) {
      this.reporter.notify(ENotificationSeverity.WARNING, {
        details: change.root.kind === ESessionRootChange.FAILED ? change.root.reason : undefined,
        title,
      });
    }
  }

  /**
   * Reads the held session again after a change; a failure keeps the stale root on screen.
   */
  private async reread(): Promise<void> {
    const reread: Maybe<(tool: string) => Promise<SessionRestore<T>>> = this.options.follow?.reread;

    if (!reread) {
      return;
    }

    try {
      const answer: SessionRestore<T> = await reread(this.session.tool);

      if (answer && this.accept(answer)) {
        this.log.info(`The ${this.options.subject} was read again:`, `revision ${answer.revision}`);
        this.options.follow?.refreshed?.(answer);
      }
    } catch (error: unknown) {
      this.log.warn(`Could not read the ${this.options.subject} again:`, transformError(error));
    }
  }
}
