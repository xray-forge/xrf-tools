import { inject, Injectable } from "@wirestate/core";
import { Computed, flowResult, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError, XrfApplicationError } from "@xrf/errors";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import {
  ETextureSource,
  TextureContentSave,
  TextureDescription,
  TextureDescriptorForm,
  TEXTURES_JOB_SAVE_AS,
  TextureSaveAsBump,
  TextureSaveAsOutcome,
  TextureSaveAsPlan,
  TextureSaveAsTarget,
} from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { describeTextureSaveAsOutcome } from "@/tools/textures-editor/lib/describe-texture-save-as-outcome";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

/**
 * Name and bump map choice of a copy.
 */
export interface ITextureSaveAs {
  /** Texture name of the copy, such as `ston\ston_beton05_copy`, in the roots of the original. */
  destination: string;
  /** Whether the copy gets its own bump map or uses the original's. */
  bump: TextureSaveAsBump;
}

/**
 * Saves the open texture with its edits under a new name, then opens the copy. The original is not changed.
 *
 * The backend plans the copy first, and the dialog shows that plan before anything is written.
 */
@Injectable()
export class TextureSaveAsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly saveAs: JobOperation<TextureSaveAsOutcome> = new JobOperation(this.log, {
    kinds: [TEXTURES_JOB_SAVE_AS],
  });

  /** Plan of the last checked copy: its files and changed fields. */
  @Observable()
  public plan: AsyncState<TextureSaveAsPlan> = AsyncState.idle();

  /**
   * Whether a copy can be saved, which needs a loose texture opened from its roots and no other copy being written.
   */
  @Computed()
  public get canSaveAs(): boolean {
    return (
      // A file outside every root is described without a material and has no texture name to copy.
      Boolean(this.selectionService.selected.value?.targets && this.selectionService.selected.value.material) &&
      this.documentService.form !== null &&
      !this.saveAs.isRunning
    );
  }

  public constructor(
    private readonly selectionService: TextureSelectionService = inject(TextureSelectionService),
    private readonly documentService: TextureDocumentService = inject(TextureDocumentService)
  ) {}

  /**
   * Checks the name of a copy and plans it, writing nothing.
   *
   * The previous plan stays while the next one loads or when the name is refused, so the dialog keeps its size.
   *
   * @param request - Name and bump map choice of the copy.
   */
  @LatestFlow("plan")
  public *review(request: ITextureSaveAs): TFlow {
    const { destination, bump } = request;
    const target: Nullable<TextureSaveAsTarget> = this.toTarget(destination);
    const form: Nullable<TextureDescriptorForm> = this.documentService.form;

    if (!target || !form) {
      this.plan = this.plan.asIdle();

      return;
    }

    if (!destination.trim()) {
      this.plan = this.plan.asFailed(new XrfApplicationError("Enter a name for the copy."));

      return;
    }

    this.plan = this.plan.asLoading();

    try {
      const plan: TextureSaveAsPlan = yield* call(texturesCommands.planSaveAs({ target, form, bump }));

      this.plan = this.plan.asReady(plan);
    } catch (error: unknown) {
      this.plan = this.plan.asFailed(transformError(error));
    }
  }

  /**
   * Writes the copy, then opens it.
   *
   * @param request - Name and bump map choice of the copy.
   * @param isForced - Whether to replace existing files, which the user must have confirmed.
   * @returns Completion of the job, or null when it did not start.
   */
  @LeadingFlow("saveAs")
  public *run(request: ITextureSaveAs, isForced: boolean): TFlow<Nullable<TCommandCompletion<TextureSaveAsOutcome>>> {
    const description: Nullable<TextureDescription> = this.selectionService.selected.value;
    const target: Nullable<TextureSaveAsTarget> = this.toTarget(request.destination);
    const form: Nullable<TextureDescriptorForm> = this.documentService.form;
    const sources: Nullable<TextureDescription["targets"]> = description?.targets ?? null;
    const texture: Nullable<TextureContentSave> = sources ? this.documentService.toContentSave(sources) : null;

    if (
      !description ||
      !sources ||
      !target ||
      !form ||
      (this.documentService.texture.isEdited("content") && !texture)
    ) {
      return null;
    }

    this.log.info("Saving texture as:", target.reference, "->", target.destination);

    const completion: Nullable<TCommandCompletion<TextureSaveAsOutcome>> = yield* this.saveAs.run({
      kind: TEXTURES_JOB_SAVE_AS,
      invoke: (id: string, progress) =>
        texturesCommands.saveAs(
          {
            target,
            form,
            sources,
            texture,
            bump: request.bump,
            isForced,
          },
          id,
          progress
        ),
      describe: (outcome: IJobOutcome<TextureSaveAsOutcome>): IJobNotice =>
        describeTextureSaveAsOutcome(target.reference, target.destination, outcome),
    });

    if (!completion || completion.error || completion.result.outcome === EJobOutcome.CANCELLED) {
      return completion;
    }

    this.plan = this.plan.asIdle();

    // The copy opens without unsaved changes. `flowResult` is needed because the decorator returns a cancellable
    // promise.
    yield* call(
      flowResult(
        this.selectionService.open(
          { kind: ETextureSource.ASSET, reference: completion.result.reference },
          description.roots
        )
      )
    );

    return completion;
  }

  /**
   * Creates the target of a copy of the open texture.
   *
   * @param destination - Texture name of the copy.
   * @returns The target, or null when no loose texture is open.
   */
  private toTarget(destination: string): Nullable<TextureSaveAsTarget> {
    const description: Nullable<TextureDescription> = this.selectionService.selected.value;

    if (!description?.targets) {
      return null;
    }

    return { roots: description.roots, reference: description.reference, destination };
  }
}
