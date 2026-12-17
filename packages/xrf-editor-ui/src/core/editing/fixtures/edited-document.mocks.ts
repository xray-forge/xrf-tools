import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { EditedDocument, IEditedDocumentOptions, IEditedPart, IEditedPartOptions } from "@/core/editing";

/** What the mocked files say; an absent name is a value like any other. */
export interface IMockSource {
  readonly x: number;
  readonly y: number;
  readonly name?: Nullable<string>;
}

export interface IMockEditedDocument {
  document: EditedDocument<IMockSource>;
  part: IEditedPart<IMockSource>;
}

/**
 * Opens a document of a few plain fields.
 *
 * @param options - How it is saved; never without them.
 * @param partOptions - How its fields are compared and shown.
 * @returns The document, open with `x` and `y` at zero, and its part.
 */
export function mockEditedDocument(
  options: IEditedDocumentOptions<IMockSource> = {},
  partOptions: Partial<IEditedPartOptions<IMockSource, IMockSource>> = {}
): IMockEditedDocument {
  const document: EditedDocument<IMockSource> = new EditedDocument(new Logger("edited-document.mocks"), options);
  const part: IEditedPart<IMockSource> = document.part<IMockSource>({
    read: (source, key) => source[key],
    ...partOptions,
  });

  document.open({ x: 0, y: 0 });

  return { document, part };
}
