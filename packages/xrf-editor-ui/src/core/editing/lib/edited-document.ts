import { BoundAction, Computed, flowResult, makeObservable, Observable, RefObservable } from "@wirestate/mobx";
import { cancelFlows, LeadingFlow, TFlow } from "@xrf/flow";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { noop } from "@/lib/callbacks/noop";

import { EditHistory, IEditGesture } from "./edit-history";
import { EditedPart, IEditedPart, IEditedPartOptions } from "./edited-part";
import { IEditHistory } from "./tool-document";

/** How a document's changes reach the files, which the layer that writes them gives as it saves. */
export interface IDocumentWriter<S extends object> {
  /** Whether this source can be written at all; it can without it. */
  canWrite?: (source: S) => boolean;
  /**
   * Writes the parts' changes.
   *
   * @param source - What the files said as the save began.
   * @returns What they say now, or null where nothing was written.
   */
  write: (source: S) => TFlow<Nullable<S>>;
}

/**
 * What one save writes: what the files say, the edits over it, and the steps that made them. Parts are declared as the
 * document is made. The owner opens it on a subject, and closes it as the tool is left. It knows nothing of how it is
 * written: a writer is given to each save, and a `WrittenDocument` binds one for the shell.
 */
export class EditedDocument<S extends object> {
  /** What the files say, or null while nothing is open. Replaced as a whole, never changed. */
  @RefObservable()
  public source: Nullable<S> = null;

  @Observable()
  public isSaving: boolean = false;

  // A part's values are its own, so the document holds parts of any.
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
   * @param writer - How the changes would be written.
   * @returns Whether a save through it would write something now.
   */
  public canSaveWith(writer: IDocumentWriter<S>): boolean {
    return !this.isSaving && this.unsavedCount > 0 && this.source !== null && (writer.canWrite?.(this.source) ?? true);
  }

  /**
   * Declares values of one kind. Name the values' type: `document.part<IFields>({ … })`.
   *
   * @param options - How they are read, compared and shown.
   * @returns The part to read and change them through.
   */
  public part<V extends object>(options: IEditedPartOptions<S, V>): IEditedPart<V> {
    const part: EditedPart<S, V> = new EditedPart(this, this.steps, options);

    this.parts.push(part);

    return part;
  }

  /** Opens another subject, with no edits and no steps. A save still writing the last one is no longer waited for. */
  @BoundAction()
  public open(source: S): void {
    this.reset(source);
  }

  /** Lets the subject go with its edits and steps. Edits sent after it are ignored. */
  @BoundAction()
  public close(): void {
    this.reset(null);
  }

  /**
   * Takes the same subject read again. Edits stay, and so do the steps unless one of them changed a key that moved:
   * they no longer lead anywhere, and are dropped. While a save writes, what moved is taken for what it writes.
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
   * Makes one step of every value changed while the callback runs; one that changes nothing leaves no step. Edits to
   * the same keys join one step until the history is sealed.
   *
   * The callback reads and changes parts at once and nothing else. It throws, and puts every value back, where the
   * callback itself throws, returns a promise, or starts another edit, a gesture or an undo. Changing a part outside
   * any callback throws too.
   *
   * @param label - What the step does, as Undo names it: "Move wpn_ak74".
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
   * Makes one step of its own, joined with no edit before or after it: a discrete act such as a drop or a choice, which
   * two of in a row are two steps even to the same keys.
   *
   * @param label - What the step does.
   * @param change - Changes the parts, as `edit`'s does.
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
   * @param label - What the step does.
   * @returns The gesture to change values through and to commit or cancel.
   */
  @BoundAction()
  public begin(label: string): IEditGesture {
    if (this.source) {
      return this.steps.begin(label);
    }

    this.log.warn("Ignored a gesture in a closed document:", label);

    return { cancel: noop, change: noop, commit: noop };
  }

  /** Changes everything back to what the files say, as a step of its own. */
  @BoundAction()
  public discard(): void {
    this.step("Discard changes", () => this.parts.forEach((part: EditedPart<S, any>) => part.revert()));
  }

  /**
   * Writes what is unsaved, joining a save already writing. Steps stay, so an undo goes past it.
   *
   * @param writer - How the changes are written.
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
      // Also reached where the write throws and where the document is opened or closed meanwhile.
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
   * @param previous - What the files said when every step was still good.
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
