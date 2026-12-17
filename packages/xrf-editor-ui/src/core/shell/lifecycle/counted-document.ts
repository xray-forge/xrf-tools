import { BoundAction, Computed, makeObservable, Observable, RefObservable } from "@wirestate/mobx";
import { Nullable } from "@xrf/types";

import { IToolDocument } from "@/core/editing";

/** Writes all pending edits; false keeps the tool open. */
export type TToolSaver = () => Promise<boolean>;

/** The document of a tool that keeps its own edits and says only how many files have them: saved, but never undone. */
export class CountedDocument implements IToolDocument {
  @Observable()
  public unsavedCount: number = 0;

  public readonly unsavedUnit = "file" as const;

  public readonly isSaving: boolean = false;

  public readonly history: null = null;

  @RefObservable()
  private saver: Nullable<TToolSaver> = null;

  public constructor() {
    makeObservable(this);
  }

  @Computed()
  public get canSave(): boolean {
    return this.saver !== null;
  }

  @BoundAction()
  public update(unsavedCount: number, saver: Nullable<TToolSaver>): void {
    this.unsavedCount = unsavedCount;
    this.saver = saver;
  }

  public async save(): Promise<boolean> {
    return (await this.saver?.()) ?? false;
  }
}
