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

/**
 * Sources and settings of a bump generation.
 */
export interface ITextureBumpSources {
  /** Path of the height map, averaged across its colour channels. */
  height: string;
  /** Source of the gloss: the height map's alpha, a mask or one level for the whole surface. */
  gloss: TextureBumpGloss;
  /** Path of a normal map that replaces the normals of the height map, of the same size; null for none. */
  normalMap: Nullable<string>;
  /** Depth of the relief, as the descriptor's `bump_virtual_height`; null for the SDK's default. */
  virtualHeight: Nullable<number>;
  /** Format of both halves, which the error plane is measured against. */
  format: GenerateBumpFormat;
}

/**
 * Generates the `_bump` and `_bump#` pair of the open texture.
 *
 * The pair is written beside the texture when the run ends. The descriptor is then pointed at it as one unsaved step.
 */
@Injectable()
export class TextureBumpService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly generate: JobOperation<TextureMakeBumpOutcome> = new JobOperation(this.log, {
    kinds: [TEXTURES_JOB_MAKE_BUMP],
  });

  /**
   * Base path of the pair, or null when the open texture has no file on disk.
   */
  @Computed()
  public get destination(): Nullable<string> {
    return toBumpTarget(this.selectionService.selected.value);
  }

  /**
   * Whether a pair can be generated for the open texture.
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
   * Generates the pair, then points the descriptor at it. The descriptor is only edited, so the change can be undone
   * before a save.
   *
   * @param sources - Sources and settings of the generation.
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
            // Null selects the backend's default filter, Box, as in the SDK's generator.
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

    // The pair is on disk now, but the descriptor does not name it yet.
    this.documentService.document.step("Use the generated bump pair", () =>
      this.documentService.fields.change({
        bumpMode: this.descriptorService.bumpUseMode,
        bumpName: description.generatedBump.bump,
        virtualHeight: sources.virtualHeight,
      })
    );

    // `flowResult` is needed because the decorator returns a cancellable promise, which `yield*` would skip without an
    // error.
    yield* call(flowResult(this.selectionService.retry()));
  }
}
