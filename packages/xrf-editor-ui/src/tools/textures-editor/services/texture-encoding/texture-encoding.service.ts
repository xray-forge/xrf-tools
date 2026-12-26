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

/**
 * Request for a picture of a texture's edited content.
 */
interface ITextureContentPicture {
  documentId: SessionId;
  content: TextureContent;
}

/**
 * Compares the open texture in every candidate format and chooses the format a save writes.
 *
 * A choice is a step of the document, so an undo restores the previous content, also past a save.
 */
@Injectable()
export class TextureEncodingService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly compare: JobOperation<TextureEncodingComparison> = new JobOperation(this.log, {
    kinds: [TEXTURES_JOB_COMPARE_ENCODINGS],
  });

  /** Picture of the edited content as PNG bytes, idle while the content is the file's own. */
  @Observable()
  public preview: AsyncState<ArrayBuffer> = AsyncState.idle();

  private followed: Nullable<() => void> = null;

  /**
   * Comparison made for the open document, or null when there is none.
   */
  @Computed()
  public get comparison(): Nullable<TextureEncodingComparison> {
    const comparison: Nullable<TextureEncodingComparison> = this.compare.result;

    return comparison && comparison.documentId === this.documentService.held.value ? comparison : null;
  }

  /**
   * Format the compared pixels are to be encoded in, or null when they stay as stored.
   */
  @Computed()
  public get chosen(): Nullable<TextureEncodingFormat> {
    const content: Nullable<TextureContent> = this.documentService.content;
    const comparison: Nullable<TextureEncodingComparison> = this.comparison;

    return content && comparison && comparer.structural(content.read, comparison.read) ? content.format : null;
  }

  /**
   * Report of the chosen format, or null when none is chosen.
   */
  @Computed()
  public get chosenReport(): Nullable<TextureEncodingReport> {
    const chosen: Nullable<TextureEncodingFormat> = this.chosen;

    return this.comparison?.candidates.find((candidate) => candidate.format === chosen) ?? null;
  }

  /**
   * Edited content with its backend document, or null when the content is the file's own.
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
   * Chooses the format to encode the compared pixels in, as one step. Choosing the chosen format again returns to the
   * pixels as stored.
   *
   * It does nothing for an encode the backend did not keep.
   *
   * @param format - Candidate format to choose, or the chosen one to clear it.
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
   * Compares every candidate format against the pixels the texture was last read with. The backend's document keeps
   * those pixels when a save has replaced them since.
   *
   * @param mipFilter - SDK name of the filter that builds the mip chain, or null to compare the base level alone.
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
   * Reads the picture of the edited content. The latest call wins.
   *
   * @param picture - Content to show, or null when it is the file's own.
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
