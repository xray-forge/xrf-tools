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
 * The descriptor as a form: the names the SDK gives the numbers it stores, a person's changes to its fields, each a
 * step of the open texture's document named after the field as the form shows it, and the fields an undo or a redo
 * changed, shown in the form opened for them.
 */
@Injectable()
export class TextureDescriptorService {
  /** How long the fields an undo or a redo changed stay marked, in milliseconds. */
  public static readonly REVEAL_DURATION: number = 1500;

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The fields the last undo or redo changed while they are marked, the first of them scrolled to; null otherwise. */
  @RefObservable()
  public revealed: Nullable<ReadonlyArray<keyof TextureDescriptorForm>> = null;

  private stopRevealing: Nullable<() => void> = null;

  private revealTimer: Nullable<ReturnType<typeof setTimeout>> = null;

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

  public constructor(
    private readonly documentService: TextureDocumentService = inject(TextureDocumentService),
    private readonly commandBus: CommandBus = inject(CommandBus)
  ) {}

  /**
   * Follow what undo and redo change in the form, and ask for the vocabulary its numeric fields are named by.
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
   * Changes fields; those a control sends to the same fields join one step until it is let go.
   *
   * @param label - The field as the form names it, which the step is named after.
   * @param patch - The fields and what they become.
   */
  @BoundAction()
  public edit(label: string, patch: Partial<TextureDescriptorForm>): void {
    this.documentService.document.edit(`Change ${label}`, () => this.documentService.fields.change(patch));
  }

  /**
   * Opens the form, and marks the fields an undo or a redo changed for a moment.
   *
   * @param keys - The fields it changed.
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
