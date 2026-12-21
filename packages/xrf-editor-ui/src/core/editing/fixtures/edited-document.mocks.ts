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

/** What the mocked files say; an absent name is a value like any other. */
export interface IMockSource {
  readonly x: number;
  readonly y: number;
  readonly name?: Nullable<string>;
}

export interface IMockEditedDocument {
  document: EditedDocument<IMockSource>;
  part: IEditedPart<IMockSource>;
  /** The document as the shell sees it, saved through the writer given. */
  tool: WrittenDocument<IMockSource>;
}

/** A writer for a document that is never written. */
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
 * @param writer - How it is saved; never without one.
 * @param partOptions - How its fields are compared.
 * @returns The document, open with `x` and `y` at zero, its part, and it as published.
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

/** A history with no steps. */
const NO_STEPS: IEditHistory = { undoLabel: null, redoLabel: null, undo: noop, redo: noop, seal: noop };

/**
 * A document as the shell sees it and nothing more, for the shell's own tests of what it asks and saves.
 *
 * @param unsavedCount - The changes it holds.
 * @param save - How it is saved, which may throw; it offers no Save without one.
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
