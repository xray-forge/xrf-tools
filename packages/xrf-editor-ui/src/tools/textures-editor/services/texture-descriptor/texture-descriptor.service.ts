import { CommandBus, inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, Observable, RefObservable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import { TextureDescriptorForm, TextureVocabulary } from "@xrf/ipc/types/xrf-editor-textures";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IPanelSetActiveCommand, PANEL_SET_ACTIVE_COMMAND } from "@/core/shell/panels/panel-messages";
import { ETexturePanelId } from "@/tools/textures-editor/lib/panels/texture-panel-id";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

/**
 * Edits the descriptor's fields as steps of the open document, and reads the SDK names of their values.
 *
 * Fields changed by an undo or a redo are marked for a moment, in the descriptor panel opened for them.
 */
@Injectable()
export class TextureDescriptorService {
  /** Time a revealed field stays marked, in milliseconds. */
  public static readonly REVEAL_DURATION: number = 1500;

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Fields the last undo or redo changed, while they are marked; the form scrolls to the first one. */
  @RefObservable()
  public revealed: Nullable<ReadonlyArray<keyof TextureDescriptorForm>> = null;

  private stopRevealing: Nullable<() => void> = null;

  private revealTimer: Nullable<ReturnType<typeof setTimeout>> = null;

  /** SDK names of the numbers a descriptor stores, read once when the editor opens. */
  @Observable()
  public vocabulary: AsyncState<TextureVocabulary> = AsyncState.idle();

  /**
   * Bump mode that makes the engine bind a pair; zero until the vocabulary is read, when no pair can be generated yet.
   */
  @Computed()
  public get bumpUseMode(): number {
    return this.vocabulary.value?.bumpModeUse ?? 0;
  }

  public constructor(
    private readonly documentService: TextureDocumentService = inject(TextureDocumentService),
    private readonly commandBus: CommandBus = inject(CommandBus)
  ) {}

  /**
   * Starts following undo and redo, and reads the vocabulary.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    this.stopRevealing = this.documentService.fields.onReveal(this.reveal);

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

  @OnDeactivation()
  public onDeactivation(): void {
    this.stopRevealing?.();
    this.clearRevealTimer();
  }

  /**
   * Changes descriptor fields. Consecutive changes from one control join one step.
   *
   * @param label - Label of the field in the form, which names the step.
   * @param patch - Fields to change, with their new values.
   */
  @BoundAction()
  public edit(label: string, patch: Partial<TextureDescriptorForm>): void {
    this.documentService.document.edit(`Change ${label}`, () => this.documentService.fields.change(patch));
  }

  /**
   * Opens the descriptor panel and marks the fields an undo or a redo changed.
   *
   * @param keys - The changed fields.
   */
  @BoundAction()
  private reveal(keys: ReadonlyArray<keyof TextureDescriptorForm>): void {
    this.clearRevealTimer();
    this.revealed = keys;
    this.revealTimer = setTimeout(
      () => runInAction(() => (this.revealed = null)),
      TextureDescriptorService.REVEAL_DURATION
    );
    this.commandBus.execute<void, IPanelSetActiveCommand>(
      PANEL_SET_ACTIVE_COMMAND,
      { panelId: ETexturePanelId.DESCRIPTOR, side: "right" },
      { optional: true }
    );
  }

  private clearRevealTimer(): void {
    if (this.revealTimer) {
      clearTimeout(this.revealTimer);
      this.revealTimer = null;
    }
  }
}
