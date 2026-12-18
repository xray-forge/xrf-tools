import { inject, Injectable } from "@wirestate/core";
import { flowResult } from "@wirestate/mobx";
import { call, TFlow } from "@xrf/flow";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import {
  TextureContentSave,
  TextureDescription,
  TextureDescriptorForm,
  TEXTURES_JOB_SAVE,
  TextureSaveOutcome,
} from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { WrittenDocument } from "@/core/editing";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { describeTextureSaveOutcome } from "@/tools/textures-editor/lib/describe-texture-save-outcome";
import { ITextureSource, TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

/**
 * How the open texture is written: its descriptor and, where what it holds changed, its texture, as one job and one
 * commit, refused where either file changed since it was read. The document it publishes to the shell saves through
 * here, so the panel's Save, the toolbar, a keybind and the leave prompt save alike.
 */
@Injectable()
export class TextureSaveService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The document as the shell sees it, whose save is this service's. */
  public readonly published: WrittenDocument<ITextureSource>;

  /** The last save. */
  public readonly saving: JobOperation<TextureSaveOutcome> = new JobOperation(this.log, { kinds: [TEXTURES_JOB_SAVE] });

  public constructor(
    private readonly selectionService: TextureSelectionService = inject(TextureSelectionService),
    private readonly documentService: TextureDocumentService = inject(TextureDocumentService)
  ) {
    this.published = new WrittenDocument(documentService.document, {
      // A texture served out of an archive has no file to write; a changed texture is written from its document.
      canWrite: (source: ITextureSource) =>
        source.description.targets !== null &&
        (!documentService.texture.isEdited("content") || documentService.held.isReady),
      write: (source: ITextureSource) => this.write(source),
    });
  }

  /**
   * Saves what is unsaved.
   *
   * @returns Whether nothing is left unsaved.
   */
  public save(): Promise<boolean> {
    return this.published.save();
  }

  /**
   * Writes the descriptor as edited, every field, and the texture where what it holds changed. Then reads the texture
   * again: a written texture changes the format its descriptor names, and every write the stamps the next save is
   * guarded by.
   */
  private *write(source: ITextureSource): TFlow<Nullable<ITextureSource>> {
    const targets: Nullable<TextureDescription["targets"]> = source.description.targets;
    const form: Nullable<TextureDescriptorForm> = this.documentService.form;
    const texture: Nullable<TextureContentSave> = targets ? this.documentService.toContentSave(targets) : null;

    if (!targets || !form || (this.documentService.texture.isEdited("content") && !texture)) {
      return null;
    }

    this.log.info("Saving texture:", source.description.reference);

    const completion: Nullable<TCommandCompletion<TextureSaveOutcome>> = yield* this.saving.run({
      kind: TEXTURES_JOB_SAVE,
      invoke: (id: string, progress) =>
        texturesCommands.save({ descriptor: { form, target: targets.descriptor }, texture }, id, progress),
      describe: (outcome: IJobOutcome<TextureSaveOutcome>): IJobNotice =>
        describeTextureSaveOutcome(source.description.reference, outcome),
    });

    // A stopped save published neither file.
    if (!completion || completion.error || completion.result.outcome === EJobOutcome.CANCELLED) {
      return null;
    }

    // Through `flowResult`, because the lane decorator hands back a cancellable rather than a generator: `yield*` on it
    // iterates nothing and the re-read silently never happens.
    yield* call(flowResult(this.selectionService.retry()));

    const described: Nullable<TextureDescription> = this.selectionService.selected.value;

    return described ? this.documentService.toSource(described, texture?.content ?? source.texture) : null;
  }
}
