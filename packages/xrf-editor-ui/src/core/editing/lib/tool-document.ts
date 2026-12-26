import { Nullable } from "@xrf/types";

/**
 * Undo and redo steps of a document.
 */
export interface IEditHistory {
  /** Label of the step to undo, or null when there is none. */
  readonly undoLabel: Nullable<string>;
  /** Label of the step to redo, or null when there is none. */
  readonly redoLabel: Nullable<string>;
  undo(): void;
  redo(): void;
  /**
   * Ends the joining of edits, so the next one starts a new step even for the same keys.
   */
  seal(): void;
}

/**
 * Open document as the shell sees it: its unsaved changes, saving and history.
 */
export interface IToolDocument {
  /** Number of changes not yet saved. */
  readonly unsavedCount: number;
  readonly isSaving: boolean;
  /** Whether a save would write something now. */
  readonly canSave: boolean;
  readonly history: IEditHistory;
  /**
   * Saves the document.
   *
   * @returns Whether nothing is left unsaved.
   */
  save(): Promise<boolean>;
}
