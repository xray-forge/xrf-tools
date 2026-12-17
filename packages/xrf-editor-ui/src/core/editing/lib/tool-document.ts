import { Nullable } from "@xrf/types";

/** The steps made in a document, and the way back and forth through them. */
export interface IEditHistory {
  /** What an undo takes back, or null with nothing to undo. */
  readonly undoLabel: Nullable<string>;
  /** What a redo makes again, or null with nothing to redo. */
  readonly redoLabel: Nullable<string>;
  undo(): void;
  redo(): void;
  /** Ends the joining of edits: the next one is a step of its own, even to the same keys. */
  seal(): void;
}

/** The open document as the shell sees it: what it has unsaved, how it is saved, and its history. */
export interface IToolDocument {
  readonly unsavedCount: number;
  /** What `unsavedCount` counts, as the leave prompt says it. */
  readonly unsavedUnit: "change" | "file";
  readonly isSaving: boolean;
  /** Whether a save would write something now. */
  readonly canSave: boolean;
  /** Null for a document that cannot be undone. */
  readonly history: Nullable<IEditHistory>;
  /**
   * @returns Whether nothing is left unsaved.
   */
  save(): Promise<boolean>;
}
