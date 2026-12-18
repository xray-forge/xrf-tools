import { inject, Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, Observable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import { TextureDescriptorForm, TextureVocabulary } from "@xrf/ipc/types/xrf-editor-textures";
import { Logger } from "@xrf/logging";

import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

/**
 * The descriptor as a form: the names the SDK gives the numbers it stores, and a person's changes to its fields, each
 * a step of the open texture's document named after the field as the form shows it.
 */
@Injectable()
export class TextureDescriptorService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The names the SDK gives the numbers a descriptor stores, asked for once when the editor opens. */
  @Observable()
  public vocabulary: AsyncState<TextureVocabulary> = AsyncState.idle();

  /**
   * @returns The bump mode that makes the engine bind a pair, as the backend names it.
   *
   * Zero before the vocabulary arrives, which is a value no descriptor field is ever set to from here: nothing offers
   * to generate a pair until the form it would be set from can render.
   */
  @Computed()
  public get bumpUseMode(): number {
    return this.vocabulary.value?.bumpModeUse ?? 0;
  }

  public constructor(private readonly documentService: TextureDocumentService = inject(TextureDocumentService)) {}

  /**
   * Ask for the vocabulary the form's numeric fields are named by.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    runInAction(() => {
      this.vocabulary = this.vocabulary.asLoading();
    });

    try {
      const vocabulary: TextureVocabulary = await texturesCommands.getVocabulary();

      runInAction(() => {
        this.vocabulary = this.vocabulary.asReady(vocabulary);
      });
    } catch (error) {
      this.log.error("Failed to read the texture vocabulary:", error);

      runInAction(() => {
        this.vocabulary = this.vocabulary.asFailed(error as Error, null);
      });
    }
  }

  /**
   * Changes fields; those a control sends to the same fields join one step until it is let go.
   *
   * @param label - The field as the form names it, which the step is named after.
   * @param patch - The fields and what they become.
   */
  @BoundAction()
  public edit(label: string, patch: Partial<TextureDescriptorForm>): void {
    this.documentService.document.edit(`Change ${label}`, () => this.documentService.fields.change(patch));
  }
}
