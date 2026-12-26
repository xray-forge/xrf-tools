import { BoundAction, Computed, flowResult, makeObservable, Observable, RefObservable } from "@wirestate/mobx";
import { cancelFlows, LeadingFlow, TFlow } from "@xrf/flow";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { noop } from "@/lib/callbacks/noop";

import { EditHistory, IEditGesture } from "./edit-history";
import { EditedPart, IEditedPart, IEditedPartOptions } from "./edited-part";
import { IEditHistory } from "./tool-document";

/**
 * Writer of a document's changes to its files, passed to each save.
 */
export interface IDocumentWriter<S extends object> {
  /** Returns whether this source can be written; every source can when omitted. */
  canWrite?: (source: S) => boolean;
  /**
   * Writes the parts' changes.
   *
   * @param source - Content of the files when the save began.
   * @returns Content of the files now, or null when nothing was written.
   */
  write: (source: S) => TFlow<Nullable<S>>;
}

/**
 * Document saved as a unit: the content of its files, the edits over it, and the undo steps.
 *
 * Declare its parts when creating it. The owner opens it on a subject and closes it when the tool is left. A writer is
 * passed to each save, and a `WrittenDocument` binds one for the shell.
 */
export class EditedDocument<S extends object> {
  /** Content of the files, or null while nothing is open. Replaced as a whole, never mutated. */
  @RefObservable()
  public source: Nullable<S> = null;

  @Observable()
  public isSaving: boolean = false;

  // Each part has its own value type.
  private readonly parts: Array<EditedPart<S, any>> = [];

  private readonly steps: EditHistory = new EditHistory();

  public constructor(private readonly log: Logger) {
    makeObservable(this);
  }

  public get history(): IEditHistory {
    return this.steps;
  }

  @Computed()
  public get unsavedCount(): number {
    return this.parts.reduce((count: number, part: EditedPart<S, any>) => count + part.editedCount, 0);
  }

  /**
   * Returns whether a save through a writer would write something now.
   *
   * @param writer - Writer the save would use.
   */
  public canSaveWith(writer: IDocumentWriter<S>): boolean {
    return !this.isSaving && this.unsavedCount > 0 && this.source !== null && (writer.canWrite?.(this.source) ?? true);
  }

  /**
   * Declares a part with values of one type, named explicitly: `document.part<IFields>({ … })`.
   *
   * @param options - Functions that read and compare the values.
   * @returns The part to read and change them through.
   */
  public part<V extends object>(options: IEditedPartOptions<S, V>): IEditedPart<V> {
    const part: EditedPart<S, V> = new EditedPart(this, this.steps, options);

    this.parts.push(part);

    return part;
  }

  /**
   * Opens another subject without edits or steps, and stops waiting for a save in progress.
   */
  @BoundAction()
  public open(source: S): void {
    this.reset(source);
  }

  /**
   * Closes the subject and drops its edits and steps. Later edits are ignored.
   */
  @BoundAction()
  public close(): void {
    this.reset(null);
  }

  /**
   * Replaces the source with the same subject read again, keeping the edits.
   *
   * The steps are dropped when one of them changed a key whose content differs now. During a save they are kept,
   * because the difference is taken for the save's own write.
   */
  @BoundAction()
  public rebase(source: S): void {
    if (!this.source) {
      this.log.warn("Nothing is open to take what was read again");

      return;
    }

    const previous: S = this.source;

    this.source = source;
    this.steps.seal();
    this.parts.forEach((part: EditedPart<S, any>) => part.refresh());

    if (!this.isSaving) {
      this.dropMovedSteps(previous);
    }
  }

  /**
   * Makes one step of every value the callback changes; without a change there is no step.
   *
   * Edits to the same keys join one step until the history is sealed. The callback must be synchronous and only read
   * and change parts. It throws when the callback returns a promise or starts another edit, a gesture or an undo. This,
   * like an error of the callback itself, restores every value.
   *
   * @param label - Action of the step, as Undo names it: "Move wpn_ak74".
   * @param change - Changes the parts.
   */
  @BoundAction()
  public edit(label: string, change: () => void): void {
    if (this.source) {
      this.steps.edit(label, change);
    } else {
      this.log.warn("Ignored an edit of a closed document:", label);
    }
  }

  /**
   * Makes a separate step that never joins the edits around it, for a discrete action such as a drop or a choice.
   *
   * @param label - Action of the step.
   * @param change - Changes the parts, as in `edit`.
   */
  @BoundAction()
  public step(label: string, change: () => void): void {
    this.steps.seal();
    this.edit(label, change);
    this.steps.seal();
  }

  /**
   * Opens a step made over time, such as a drag.
   *
   * @param label - Action of the step.
   * @returns The gesture to change values through, then commit or cancel.
   */
  @BoundAction()
  public begin(label: string): IEditGesture {
    if (this.source) {
      return this.steps.begin(label);
    }

    this.log.warn("Ignored a gesture in a closed document:", label);

    return { cancel: noop, change: noop, commit: noop };
  }

  /**
   * Reverts every edit to the content of the files, as a separate step.
   */
  @BoundAction()
  public discard(): void {
    this.step("Discard changes", () => this.parts.forEach((part: EditedPart<S, any>) => part.revert()));
  }

  /**
   * Writes the unsaved changes, or joins a save in progress. Steps are kept, so undo can go past the save.
   *
   * @param writer - Writer of the changes.
   * @returns Whether nothing is left unsaved.
   */
  @BoundAction()
  public async save(writer: IDocumentWriter<S>): Promise<boolean> {
    return (await flowResult(this.writeChanges(writer))) ?? false;
  }

  @LeadingFlow()
  private *writeChanges(writer: IDocumentWriter<S>): TFlow<boolean> {
    this.steps.settle();

    const { source } = this;

    if (!this.canSaveWith(writer) || !source) {
      return this.unsavedCount === 0;
    }

    let written: Nullable<S> = null;

    this.log.info("Saving:", this.unsavedCount);
    this.isSaving = true;
    this.parts.forEach((part: EditedPart<S, any>) => part.beginSave());

    try {
      written = yield* writer.write(source);
    } finally {
      // Also reached when the write throws, and when the document is opened or closed meanwhile.
      this.source = written ?? this.source;
      this.parts.forEach((part: EditedPart<S, any>) => part.endSave(written !== null));
      this.isSaving = false;

      if (!written) {
        this.dropMovedSteps(source);
      }
    }

    return written !== null && this.unsavedCount === 0;
  }

  /**
   * Drops every step when one of them changed a key whose content in the files has changed.
   *
   * @param previous - Content of the files when the steps were still valid.
   */
  private dropMovedSteps(previous: S): void {
    const isMoved: boolean = this.parts.some((part: EditedPart<S, any>) =>
      this.steps.getChangedKeys(part).some((key: string) => part.isMoved(key, previous))
    );

    if (isMoved) {
      this.log.info("Dropped the undo steps, since what they changed was changed outside");
      this.steps.clear();
    }
  }

  private reset(source: Nullable<S>): void {
    cancelFlows(this);

    this.steps.clear();
    this.parts.forEach((part: EditedPart<S, any>) => part.clear());
    this.source = source;
  }
}
