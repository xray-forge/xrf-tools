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
 * Saves the open texture as one job: its descriptor, and its texture file when the content changed.
 *
 * Both files are written in one commit, which is refused when either changed on disk since it was read. Every save of
 * the shell goes through the document published here.
 */
@Injectable()
export class TextureSaveService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Document the shell shows and saves. */
  public readonly published: WrittenDocument<ITextureSource>;

  /** Last save. */
  public readonly saving: JobOperation<TextureSaveOutcome> = new JobOperation(this.log, { kinds: [TEXTURES_JOB_SAVE] });

  public constructor(
    private readonly selectionService: TextureSelectionService = inject(TextureSelectionService),
    private readonly documentService: TextureDocumentService = inject(TextureDocumentService)
  ) {
    this.published = new WrittenDocument(documentService.document, {
      // An archived texture has no file to write, and changed content needs the backend's document.
      canWrite: (source: ITextureSource) =>
        source.description.targets !== null &&
        (!documentService.texture.isEdited("content") || documentService.held.isReady),
      write: (source: ITextureSource) => this.write(source),
    });
  }

  /**
   * Saves the unsaved changes.
   *
   * @returns Whether nothing is left unsaved.
   */
  public save(): Promise<boolean> {
    return this.published.save();
  }

  /**
   * Writes every field of the descriptor, and the texture when its content changed, then reads the texture again.
   *
   * The new reading holds the stamps that guard the next save, and the format a written texture gives its descriptor.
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

    // A cancelled save wrote neither file.
    if (!completion || completion.error || completion.result.outcome === EJobOutcome.CANCELLED) {
      return null;
    }

    // `flowResult` is needed because the decorator returns a cancellable promise, which `yield*` would skip without an
    // error.
    yield* call(flowResult(this.selectionService.retry()));

    const described: Nullable<TextureDescription> = this.selectionService.selected.value;

    return described ? this.documentService.toSource(described, texture?.content ?? source.texture) : null;
  }
}
