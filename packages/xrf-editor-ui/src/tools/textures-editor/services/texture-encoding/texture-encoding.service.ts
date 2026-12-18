import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { comparer, Computed, Observable, reaction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { fetchBulk } from "@xrf/ipc";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import { texturesBulkRoutes } from "@xrf/ipc/commands/textures-bulk";
import {
  TextureContent,
  TextureEncodingComparison,
  TextureEncodingReport,
  TEXTURES_JOB_COMPARE_ENCODINGS,
} from "@xrf/ipc/types/xrf-editor-textures";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { TextureEncodingFormat } from "@xrf/ipc/types/xrf-texture";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeTextureCompareOutcome } from "@/tools/textures-editor/lib/describe-texture-compare-outcome";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

/** What the texture would hold, ready to be looked at beside it. */
interface ITextureContentPicture {
  documentId: SessionId;
  content: TextureContent;
}

/**
 * What every format would cost the open texture, and which one its file is to hold. A choice is a step of the
 * document that says what the file would hold, the pixels read encoded in a format, so undoing it, past a save too,
 * shows and saves what the file held before.
 */
@Injectable()
export class TextureEncodingService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly compare: JobOperation<TextureEncodingComparison> = new JobOperation(this.log, {
    kinds: [TEXTURES_JOB_COMPARE_ENCODINGS],
  });

  /** What the texture is to hold as a picture, while that is other than what its file holds. */
  @Observable()
  public preview: AsyncState<ArrayBuffer> = AsyncState.idle();

  private followed: Nullable<() => void> = null;

  /**
   * @returns The comparison of the open texture, or null when none was weighed in its document.
   */
  @Computed()
  public get comparison(): Nullable<TextureEncodingComparison> {
    const comparison: Nullable<TextureEncodingComparison> = this.compare.result;

    return comparison && comparison.documentId === this.documentService.held.value ? comparison : null;
  }

  /**
   * @returns The format the pixels weighed are to be encoded in, or null for those pixels as they were stored.
   */
  @Computed()
  public get chosen(): Nullable<TextureEncodingFormat> {
    const content: Nullable<TextureContent> = this.documentService.content;
    const comparison: Nullable<TextureEncodingComparison> = this.comparison;

    return content && comparison && comparer.structural(content.read, comparison.read) ? content.format : null;
  }

  /**
   * @returns What the chosen candidate cost, for a surface stating what a save would write.
   */
  @Computed()
  public get chosenReport(): Nullable<TextureEncodingReport> {
    const chosen: Nullable<TextureEncodingFormat> = this.chosen;

    return this.comparison?.candidates.find((candidate) => candidate.format === chosen) ?? null;
  }

  /**
   * @returns What the texture is to hold where that is other than what its file holds, with the document holding it.
   */
  @Computed()
  private get pending(): Nullable<ITextureContentPicture> {
    const documentId: Nullable<SessionId> = this.documentService.held.value;
    const content: Nullable<TextureContent> = this.documentService.content;

    return documentId && content && this.documentService.texture.isEdited("content") ? { content, documentId } : null;
  }

  public constructor(private readonly documentService: TextureDocumentService = inject(TextureDocumentService)) {}

  @OnProvision()
  public onProvision(): void {
    this.followed = reaction(() => this.pending, this.draw, { equals: comparer.structural, fireImmediately: true });
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed?.();
  }

  /**
   * Chooses the format the texture is to be encoded in from the pixels weighed, or, naming the one chosen, those pixels
   * as they were stored: one step each. An encode the document did not keep cannot be chosen.
   *
   * @param format - The candidate to choose, or the chosen one to let go.
   */
  public choose(format: TextureEncodingFormat): void {
    const comparison: Nullable<TextureEncodingComparison> = this.comparison;
    const report: Nullable<TextureEncodingReport> =
      comparison?.candidates.find((candidate: TextureEncodingReport) => candidate.format === format) ?? null;

    if (!comparison || !report || this.compare.isRunning) {
      return;
    }

    const isChosen: boolean = this.chosen === format;

    if (!isChosen && !report.isKept) {
      return;
    }

    this.documentService.document.step(isChosen ? "Keep the texture as read" : `Encode as ${report.label}`, () =>
      this.documentService.texture.change({ content: { format: isChosen ? null : format, read: comparison.read } })
    );
  }

  /**
   * Weighs every candidate format against the pixels of the reading the texture is made of: as its file holds them,
   * or as its document kept them where a save replaced them since.
   *
   * @param mipFilter - Kernel the chain is reduced with, by its SDK name, or null to weigh the base level alone.
   */
  @LeadingFlow("compare")
  public *run(mipFilter: Nullable<string>): TFlow {
    const documentId: Nullable<SessionId> = this.documentService.held.value;
    const source = this.documentService.document.source;

    if (!documentId || !source) {
      return;
    }

    this.log.info("Comparing texture encodings:", source.description.reference);

    yield* this.compare.run({
      kind: TEXTURES_JOB_COMPARE_ENCODINGS,
      invoke: (id: string, progress) =>
        texturesCommands.compareEncodings(
          { documentId, mipFilter, quality: "slow", read: source.texture.read },
          id,
          progress
        ),
      describe: (outcome: IJobOutcome<TextureEncodingComparison>): IJobNotice =>
        describeTextureCompareOutcome(source.description.reference, outcome),
    });
  }

  /**
   * Reads what the texture is to hold as a picture; the latest wins.
   *
   * @param picture - What it is to hold, or null where that is what its file holds.
   */
  @LatestFlow("preview")
  private *draw(picture: Nullable<ITextureContentPicture>): TFlow {
    if (!picture) {
      this.preview = this.preview.asIdle();

      return;
    }

    const timer: Timer = new Timer();

    this.preview = this.preview.asLoading(null);

    try {
      const bytes: ArrayBuffer = yield* call(
        fetchBulk(texturesBulkRoutes.readContent(picture.documentId, picture.content))
      );

      this.preview = this.preview.asReady(bytes);

      this.log.info(
        "Texture content decoded:",
        picture.content.format ?? "as read",
        bytes.byteLength,
        "bytes, in",
        formatDuration(timer.elapsed())
      );
    } catch (error: unknown) {
      const transformed: Error = transformError(error);

      this.log.error("Failed to decode texture content:", picture.content, transformed);

      this.preview = this.preview.asFailed(transformed, null);
    }
  }
}
