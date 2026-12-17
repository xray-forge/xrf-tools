import { Injectable } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";
import { Nullable } from "@xrf/types";

import { IToolDocument } from "@/core/editing/lib/tool-document";

/** The document the open tool edits, which undo, redo, the unsaved mark and the leave prompt are about. */
@Injectable()
export class ActiveDocumentService {
  @RefObservable()
  public document: Nullable<IToolDocument> = null;

  @BoundAction()
  public publish(document: IToolDocument): void {
    this.document = document;
  }

  /** Withdraws a document, unless another one took its place. */
  @BoundAction()
  public release(document: IToolDocument): void {
    if (this.document === document) {
      this.document = null;
    }
  }
}
