import { Injectable } from "@wirestate/core";
import { BoundAction, RefObservable } from "@wirestate/mobx";
import { Nullable } from "@xrf/types";

import { IToolDocument } from "@/core/editing/lib/tool-document";

/**
 * Service that holds the open tool's document, used by undo, redo, the unsaved mark and the leave prompt.
 */
@Injectable()
export class ActiveDocumentService {
  @RefObservable()
  public document: Nullable<IToolDocument> = null;

  @BoundAction()
  public publish(document: IToolDocument): void {
    this.document = document;
  }

  /**
   * Withdraws a document, unless another one has replaced it.
   */
  @BoundAction()
  public release(document: IToolDocument): void {
    if (this.document === document) {
      this.document = null;
    }
  }
}
