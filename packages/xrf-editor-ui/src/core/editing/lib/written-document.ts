import { Nullable } from "@xrf/types";

import { EditedDocument, IDocumentWriter } from "./edited-document";
import { IEditHistory, IToolDocument } from "./tool-document";

/**
 * An edited document with the writer that saves it, as the shell sees it: published by the layer that owns writing, so
 * a Save from the toolbar, a keybind or the leave prompt all go the same way.
 */
export class WrittenDocument<S extends object> implements IToolDocument {
  public readonly unsavedUnit = "change" as const;

  public constructor(
    private readonly document: EditedDocument<S>,
    private readonly writer: IDocumentWriter<S>
  ) {}

  public get unsavedCount(): number {
    return this.document.unsavedCount;
  }

  public get isSaving(): boolean {
    return this.document.isSaving;
  }

  public get canSave(): boolean {
    return this.document.canSaveWith(this.writer);
  }

  public get history(): Nullable<IEditHistory> {
    return this.document.history;
  }

  public save(): Promise<boolean> {
    return this.document.save(this.writer);
  }
}
