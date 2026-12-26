import { EventBus, EventUnsubscribe, WireEvent } from "@wirestate/core";
import { BoundAction, comparer, Computed, makeObservable, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { assertExhaustive, Maybe, Nullable } from "@xrf/types";

import { SESSION_CHANGE_EVENT } from "#/session/session.types";
import { isOlderSessionAnswer, isSessionMovedPast } from "#/session/session.utils";
import { ESessionRootChange, SessionChange } from "#/types/xrf-editor-core";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";

/**
 * Query that reads one part of an open session, such as a generated `describe_<part>` command.
 *
 * @param sessionId - Session the part belongs to.
 * @param key - Key within the part, such as an object's id; absent for a part read whole.
 * @returns The part and the revision it was read at.
 */
export type TSessionPartQuery<T, K = void> = (sessionId: SessionId, key: K) => Promise<SessionSnapshot<T>>;

/**
 * Session a resource follows, and the key it reads the part by.
 */
interface ISessionPartSubject<K> {
  sessionId: SessionId;
  key: K;
}

/**
 * One part of an open session, kept with the revision it was read at.
 *
 * The part is read on attach, and again when a newer change marks one of `parts` stale or derives the session anew. An
 * answer older than the held one, or for a session or key no longer followed, is dropped. A failed read keeps the held
 * value.
 *
 * Attaching with another key (`K`) clears the value at once, so one key's value never shows for another.
 *
 * A `deriving`, `stale` or `failed` change keeps the value as it is. The service that holds the session's root reports
 * that state, such as `LevelLoadService.isStale` for a level.
 */
export class SessionPartResource<T, K = void> {
  /** Last answer, with its session and revision. */
  @Observable()
  private answer: AsyncState<SessionSnapshot<T>> = AsyncState.idle<SessionSnapshot<T>>();

  /** Session followed and key read, or null when detached. */
  private subject: Nullable<ISessionPartSubject<K>> = null;

  /** Number of the latest read, so an answer overtaken by another read or a detach is dropped. */
  private reads: number = 0;

  /** Latest read started, which an attach waits for. */
  private pending: Promise<void> = Promise.resolve();

  private unsubscribe: Nullable<EventUnsubscribe> = null;

  /**
   * @param eventBus - Event bus that carries session changes.
   * @param parts - Names of the parts the value is read from, as generated `*_PART` constants.
   * @param query - The part's `describe_<part>` query.
   */
  public constructor(
    private readonly eventBus: EventBus,
    private readonly parts: ReadonlyArray<string>,
    private readonly query: TSessionPartQuery<T, K>
  ) {
    // Composed state is not activated by the container's observable plugin.
    makeObservable(this);
  }

  /**
   * Loading state of the part, which keeps the held value during a read and after a failed one.
   */
  @Computed()
  public get state(): AsyncState<T> {
    return this.answer.map((snapshot: SessionSnapshot<T>) => snapshot.value);
  }

  /**
   * Last value read, or null before the first answer.
   */
  @Computed()
  public get value(): Nullable<T> {
    return this.answer.value?.value ?? null;
  }

  /**
   * Last value read with its session and revision, or null before the first answer.
   */
  @Computed()
  public get snapshot(): Nullable<SessionSnapshot<T>> {
    return this.answer.value;
  }

  @Computed()
  public get isLoading(): boolean {
    return this.answer.isLoading;
  }

  /**
   * Error of the last read, or null.
   */
  @Computed()
  public get error(): Nullable<Error> {
    return this.answer.error;
  }

  /**
   * Follows a session's part and reads it now.
   *
   * A session followed before is detached, and a value read by another key is cleared.
   *
   * @param sessionId - Session whose part to read.
   * @param key - Key within the part; absent for a part read whole.
   * @returns Resolves once the latest read settles, including any that overtakes this one.
   */
  @BoundAction()
  public attach(sessionId: SessionId, key: K): Promise<void> {
    if (this.subject?.sessionId !== sessionId) {
      this.detach();
      this.unsubscribe = this.eventBus.subscribe(SESSION_CHANGE_EVENT, this.onSessionChange);
    } else if (!comparer.structural(this.subject.key, key)) {
      this.forget();
    }

    this.subject = { key, sessionId };

    void this.fetch();

    return this.settle();
  }

  /**
   * Waits for the latest read, and for any that overtakes it meanwhile.
   */
  private async settle(): Promise<void> {
    let pending: Promise<void>;

    do {
      pending = this.pending;
      await pending;
    } while (pending !== this.pending);
  }

  /**
   * Stops following the session and clears the value.
   */
  @BoundAction()
  public detach(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
    this.subject = null;
    this.forget();
  }

  /**
   * Clears the value and drops any read in progress.
   */
  private forget(): void {
    this.reads += 1;
    this.answer = this.answer.asIdle(null);
  }

  /**
   * Reads the part again when a newer change affects it.
   *
   * @param event - Change to any open session.
   */
  @BoundAction()
  private onSessionChange(event: WireEvent<SessionChange>): void {
    const change: Maybe<SessionChange> = event.payload;

    if (!change || change.sessionId !== this.subject?.sessionId) {
      return;
    }

    switch (change.root.kind) {
      case ESessionRootChange.KEPT:
      case ESessionRootChange.DERIVED:
        if (this.isNamedBy(change) && this.isMovedPast(change)) {
          void this.fetch();
        }

        return;

      case ESessionRootChange.DERIVING:
      case ESessionRootChange.STALE:
      case ESessionRootChange.FAILED:
        return;

      default:
        return assertExhaustive(change.root);
    }
  }

  /**
   * Starts a read, keeping the held value until the answer arrives.
   */
  private fetch(): Promise<void> {
    const subject: Nullable<ISessionPartSubject<K>> = this.subject;
    const read: number = ++this.reads;

    if (!subject) {
      return this.pending;
    }

    this.noteLoading();
    // An error while storing the answer fails the read, as a failed query does.
    this.pending = this.query(subject.sessionId, subject.key)
      .then((answer: SessionSnapshot<T>) => this.noteAnswer(read, answer))
      .catch((error: unknown) => this.noteFailure(read, transformError(error)));

    return this.pending;
  }

  @BoundAction()
  private noteLoading(): void {
    this.answer = this.answer.asLoading();
  }

  @BoundAction()
  private noteAnswer(read: number, answer: SessionSnapshot<T>): void {
    const held: Nullable<SessionSnapshot<T>> = this.answer.value;

    if (
      read !== this.reads ||
      answer.sessionId !== this.subject?.sessionId ||
      (held && isOlderSessionAnswer(held, answer))
    ) {
      return;
    }

    this.answer = this.answer.asReady(answer);
  }

  @BoundAction()
  private noteFailure(read: number, error: Error): void {
    if (read === this.reads) {
      this.answer = this.answer.asFailed(error, this.answer.value);
    }
  }

  /**
   * Returns whether `change` marks one of the parts stale or derives the session anew, which makes every part stale.
   */
  private isNamedBy(change: SessionChange): boolean {
    return (
      change.root.kind === ESessionRootChange.DERIVED ||
      change.staleParts.some((part: string) => this.parts.includes(part))
    );
  }

  /**
   * Returns whether `change` is newer than the held value; any change is before the first answer.
   */
  private isMovedPast(change: SessionChange): boolean {
    const held: Nullable<SessionSnapshot<T>> = this.answer.value;

    return !held || isSessionMovedPast(held, change);
  }
}
