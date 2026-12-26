import { EditedDocument, IDocumentWriter } from "./edited-document";
import { IEditHistory, IToolDocument } from "./tool-document";

/**
 * Edited document bound to the writer that saves it, as the shell sees it.
 *
 * The layer that owns writing publishes it, so the toolbar, a keybind and the leave prompt all save the same way.
 */
export class WrittenDocument<S extends object> implements IToolDocument {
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

  public get history(): IEditHistory {
    return this.document.history;
  }

  public save(): Promise<boolean> {
    return this.document.save(this.writer);
  }
}
