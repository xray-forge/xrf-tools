import { inject, Injectable } from "@wirestate/core";
import { Computed, flowResult } from "@wirestate/mobx";
import { call, LeadingFlow, TFlow } from "@xrf/flow";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import {
  TextureBumpGloss,
  TextureDescription,
  TextureMakeBumpOutcome,
  TEXTURES_JOB_MAKE_BUMP,
} from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { GenerateBumpFormat } from "@xrf/ipc/types/xrf-texture";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { describeTextureBumpOutcome } from "@/tools/textures-editor/lib/describe-texture-bump-outcome";
import { toBumpTarget } from "@/tools/textures-editor/lib/texture-bump-target";
import { TextureDescriptorService } from "@/tools/textures-editor/services/texture-descriptor";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

/** What a generation was asked to build the pair from. */
export interface ITextureBumpSources {
  /** The relief, averaged across its colour channels. Required; everything else refines it. */
  height: string;
  /** Where the gloss comes from: the height map's own alpha, as the SDK reads it, a mask, or one level everywhere. */
  gloss: TextureBumpGloss;
  /** Normals to use instead of the ones the height implies, of the same size. */
  normalMap: Nullable<string>;
  /** `bump_virtual_height` of the descriptor, which decides how deep the relief is derived at; null for the SDK's. */
  virtualHeight: Nullable<number>;
  /** What both halves are written in, which the error plane is measured against. */
  format: GenerateBumpFormat;
}

/**
 * Generating the `_bump` and `_bump#` pair the open texture binds.
 *
 * Unlike a format choice, this is not pending: the pair is written the moment the run finishes, beside the texture it
 * belongs to. What it leaves pending is the descriptor - a pair on disk that no `.thm` points at binds nothing - so a
 * successful run points the descriptor's fields at the pair, as one step, and leaves them for an ordinary save.
 */
@Injectable()
export class TextureBumpService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly generate: JobOperation<TextureMakeBumpOutcome> = new JobOperation(this.log, {
    kinds: [TEXTURES_JOB_MAKE_BUMP],
  });

  /**
   * @returns Where the pair would be written, or null when the open texture has no file on disk.
   */
  @Computed()
  public get destination(): Nullable<string> {
    return toBumpTarget(this.selectionService.selected.value);
  }

  /**
   * @returns Whether a pair can be generated for what is on screen.
   */
  @Computed()
  public get canGenerate(): boolean {
    return this.destination !== null && !this.generate.isRunning;
  }

  public constructor(
    private readonly selectionService: TextureSelectionService = inject(TextureSelectionService),
    private readonly documentService: TextureDocumentService = inject(TextureDocumentService),
    private readonly descriptorService: TextureDescriptorService = inject(TextureDescriptorService)
  ) {}

  /**
   * Build the pair, then point the descriptor at it.
   *
   * The descriptor is edited rather than written. A generation that also saved would be two acts behind one button,
   * and the fields it touches are ones a person may want to look at - or undo - before they reach disk.
   *
   * @param sources - What to build the pair from.
   */
  @LeadingFlow("generate")
  public *run(sources: ITextureBumpSources): TFlow {
    const description: Nullable<TextureDescription> = this.selectionService.selected.value;
    const destination: Nullable<string> = this.destination;

    if (!description || !destination) {
      return;
    }

    this.log.info("Generating bump pair for:", destination);

    const completion: Nullable<TCommandCompletion<TextureMakeBumpOutcome>> = yield* this.generate.run({
      kind: TEXTURES_JOB_MAKE_BUMP,
      invoke: (id: string, progress) =>
        texturesCommands.makeBump(
          {
            destination,
            format: sources.format,
            gloss: sources.gloss,
            height: sources.height,
            // The backend's own chain, the Box the SDK's generator leaves its parameters at.
            mipFilter: null,
            normalMap: sources.normalMap,
            quality: "slow",
            virtualHeight: sources.virtualHeight,
          },
          id,
          progress
        ),
      describe: (outcome: IJobOutcome<TextureMakeBumpOutcome>): IJobNotice =>
        describeTextureBumpOutcome(
          description.reference,
          outcome,
          this.descriptorService.vocabulary.value?.minimumGlossPower ?? null
        ),
    });

    if (!completion || completion.error || completion.result?.outcome === EJobOutcome.CANCELLED) {
      return;
    }

    // The pair exists on disk and the descriptor does not name it yet, which is the one state this leaves behind.
    this.documentService.document.step("Use the generated bump pair", () =>
      this.documentService.fields.change({
        bumpMode: this.descriptorService.bumpUseMode,
        bumpName: description.generatedBump.bump,
        virtualHeight: sources.virtualHeight,
      })
    );

    // Through `flowResult`, because the lane decorator hands back a cancellable rather than a generator:
    // `yield*` on it iterates nothing and the re-read silently never happens.
    yield* call(flowResult(this.selectionService.retry()));
  }
}
