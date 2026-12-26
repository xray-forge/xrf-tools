import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import {
  EditedDocument,
  IDocumentWriter,
  IEditedPart,
  IEditedPartOptions,
  IEditHistory,
  IToolDocument,
  WrittenDocument,
} from "@/core/editing";
import { noop } from "@/lib/callbacks/noop";

/**
 * Content of the mocked files; a null or absent name is an ordinary value.
 */
export interface IMockSource {
  readonly x: number;
  readonly y: number;
  readonly name?: Nullable<string>;
}

export interface IMockEditedDocument {
  document: EditedDocument<IMockSource>;
  part: IEditedPart<IMockSource>;
  /** Document as the shell sees it, saved through the given writer. */
  tool: WrittenDocument<IMockSource>;
}

/**
 * Writer that never writes.
 */
const UNWRITTEN: IDocumentWriter<IMockSource> = {
  canWrite: () => false,
  // eslint-disable-next-line require-yield
  *write() {
    return null;
  },
};

/**
 * Opens a document of a few plain fields.
 *
 * @param writer - Writer that saves it; by default it cannot be saved.
 * @param partOptions - Overrides of how its fields are read and compared.
 * @returns The document, open with `x` and `y` at zero, its part, and its shell view.
 */
export function mockEditedDocument(
  writer: IDocumentWriter<IMockSource> = UNWRITTEN,
  partOptions: Partial<IEditedPartOptions<IMockSource, IMockSource>> = {}
): IMockEditedDocument {
  const document: EditedDocument<IMockSource> = new EditedDocument(new Logger("edited-document.mocks"));
  const part: IEditedPart<IMockSource> = document.part<IMockSource>({
    read: (source, key) => source[key],
    ...partOptions,
  });

  document.open({ x: 0, y: 0 });

  return { document, part, tool: new WrittenDocument(document, writer) };
}

/**
 * History without steps.
 */
const NO_STEPS: IEditHistory = { undoLabel: null, redoLabel: null, undo: noop, redo: noop, seal: noop };

/**
 * Creates a document with only what the shell sees, for tests of the shell.
 *
 * @param unsavedCount - Number of unsaved changes.
 * @param save - Saves it and may throw; without one it cannot be saved.
 * @returns The document.
 */
export function mockToolDocument(unsavedCount: number, save?: () => Promise<boolean>): IToolDocument {
  return {
    unsavedCount,
    isSaving: false,
    canSave: save !== undefined,
    history: NO_STEPS,
    save: async () => (await save?.()) ?? false,
  };
}
