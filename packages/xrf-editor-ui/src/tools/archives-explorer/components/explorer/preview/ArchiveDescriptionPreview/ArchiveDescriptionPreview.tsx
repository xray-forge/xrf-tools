import { useInjection } from "@wirestate/react";
import { AsyncState } from "@xrf/async";
import { formatBytes } from "@xrf/format";
import {
  ArchiveDescribeError,
  ArchiveFileDescription,
  EArchiveDescribeError,
  EArchiveFormatDescription,
} from "@xrf/ipc/types/xrf-editor-archives";
import { useKeepPreviousValue } from "@xrf/react/keep-previous-value";
import { assertExhaustive, Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ContentState } from "@xrf/ui/layout/content-state";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ReactElement } from "react";

import { TArchiveContent } from "@/core/archive/lib/selection";
import { ArchivePreviewService } from "@/tools/archives-explorer/services/archive-preview";

import { ArchiveAnmDescriptionView } from "./ArchiveAnmDescriptionView";
import { ArchiveChunksDescriptionView } from "./ArchiveChunksDescriptionView";
import { ArchiveDetailDescriptionView } from "./ArchiveDetailDescriptionView";
import { ArchiveDetailLibraryDescriptionView } from "./ArchiveDetailLibraryDescriptionView";
import { ArchiveEfdView } from "./ArchiveEfdView";
import { ArchiveGameMtlView } from "./ArchiveGameMtlView";
import { ArchiveLevelDescriptionView } from "./ArchiveLevelDescriptionView";
import { ArchiveLevelEnvModView } from "./ArchiveLevelEnvModView";
import { ArchiveLevelFogVolView } from "./ArchiveLevelFogVolView";
import { ArchiveLevelGameView } from "./ArchiveLevelGameView";
import { ArchiveLevelGeomView } from "./ArchiveLevelGeomView";
import { ArchiveLevelLightsView } from "./ArchiveLevelLightsView";
import { ArchiveLevelHomView, ArchiveLevelSomView } from "./ArchiveLevelOcclusionView";
import { ArchiveLevelAiView, ArchiveLevelCollisionView } from "./ArchiveLevelPartView";
import { ArchiveLevelPsStaticView } from "./ArchiveLevelPsStaticView";
import { ArchiveLevelSndStaticView } from "./ArchiveLevelSndStaticView";
import { ArchiveLevelSpawnView } from "./ArchiveLevelSpawnView";
import { ArchiveLevelWallmarksView } from "./ArchiveLevelWallmarksView";
import { ArchiveLightAnimView } from "./ArchiveLightAnimView";
import { ArchiveOmfDescriptionView } from "./ArchiveOmfDescriptionView";
import { ArchiveParticlesDescriptionView } from "./ArchiveParticlesDescriptionView";
import { ArchivePpeDescriptionView } from "./ArchivePpeDescriptionView";
import { ArchiveShaderCompilerView } from "./ArchiveShaderCompilerView";
import { ArchiveShadersDescriptionView } from "./ArchiveShadersDescriptionView";
import { ArchiveSoundEnvironmentView } from "./ArchiveSoundEnvironmentView";
import { ArchiveSpawnDescriptionView } from "./ArchiveSpawnDescriptionView";
import { ArchiveThmDescriptionView } from "./ArchiveThmDescriptionView";

/**
 * Describes why the backend did not describe a file.
 *
 * @param reason - Refusal of the backend.
 * @returns Text shown in place of the description.
 */
function describeRefusal(reason: ArchiveDescribeError): string {
  switch (reason.kind) {
    case EArchiveDescribeError.NO_DESCRIBER:
      return reason.extension
        ? `Nothing reads .${reason.extension} files yet. Their metadata is still available in Details.`
        : "Nothing reads files without an extension yet. Their metadata is still available in Details.";
    case EArchiveDescribeError.TOO_LARGE:
      return (
        `This file is ${formatBytes(reason.size)}, past the ${formatBytes(reason.maximum)} limit for reading a ` +
        "file whole to describe it. Its metadata is still available in Details."
      );
    default:
      return assertExhaustive(reason);
  }
}

/**
 * Renders the view for the format of a description.
 *
 * @param description - Description of the file.
 * @param props - Props passed to the view.
 * @returns View of the format, or the reason the file has no description.
 */
function renderDescription(description: ArchiveFileDescription, props: BaseComponentProps): ReactElement {
  const { "data-testid": dataTestId, id, className } = props;

  switch (description.format.kind) {
    case EArchiveFormatDescription.ANM:
      return (
        <ArchiveAnmDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.CHUNKS:
      return (
        <ArchiveChunksDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.DETAIL:
      return (
        <ArchiveDetailDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.DETAIL_LIBRARY:
      return (
        <ArchiveDetailLibraryDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.EFD:
      return (
        <ArchiveEfdView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.GAME_MTL:
      return (
        <ArchiveGameMtlView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL:
      return (
        <ArchiveLevelDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.LEVEL_AI:
      return (
        <ArchiveLevelAiView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_COLLISION:
      return (
        <ArchiveLevelCollisionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_ENV_MOD:
      return (
        <ArchiveLevelEnvModView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_FOG_VOL:
      return (
        <ArchiveLevelFogVolView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.LEVEL_GAME:
      return (
        <ArchiveLevelGameView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_GEOM:
      return (
        <ArchiveLevelGeomView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_HOM:
      return (
        <ArchiveLevelHomView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_LIGHTS:
      return (
        <ArchiveLevelLightsView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_PS_STATIC:
      return (
        <ArchiveLevelPsStaticView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_SND_STATIC:
      return (
        <ArchiveLevelSndStaticView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.LEVEL_SOM:
      return (
        <ArchiveLevelSomView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_SPAWN:
      return (
        <ArchiveLevelSpawnView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.LEVEL_WALLMARKS:
      return (
        <ArchiveLevelWallmarksView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.LIGHT_ANIM:
      return (
        <ArchiveLightAnimView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.SHADER_COMPILER:
      return (
        <ArchiveShaderCompilerView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.SOUND_ENVIRONMENT:
      return (
        <ArchiveSoundEnvironmentView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.OMF:
      return (
        <ArchiveOmfDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.PARTICLES:
      return (
        <ArchiveParticlesDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.PPE:
      return (
        <ArchivePpeDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.SHADERS:
      return (
        <ArchiveShadersDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.SPAWN:
      return (
        <ArchiveSpawnDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
        />
      );

    case EArchiveFormatDescription.THM:
      return (
        <ArchiveThmDescriptionView
          data-testid={dataTestId}
          id={id}
          className={className}
          description={description.format.description}
          scope={description.scope}
        />
      );

    case EArchiveFormatDescription.UNSUPPORTED:
      return (
        <EmptyState
          data-testid={dataTestId}
          id={id}
          className={className}
          title={"No description yet"}
          description={describeRefusal(description.format.reason)}
        />
      );

    default:
      return assertExhaustive(description.format);
  }
}

/**
 * Preview of a binary file as the backend's description of it.
 */
export function ArchiveDescriptionPreview({
  "data-testid": dataTestId = "archive-description-preview",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const previewService: ArchivePreviewService = useInjection(ArchivePreviewService);
  const content: AsyncState<Nullable<TArchiveContent>> = previewService.content;

  // The previous description stays on screen while the next one is read.
  const described: Nullable<TArchiveContent & { kind: "description" }> = useKeepPreviousValue(
    content.value?.kind === "description" ? content.value : null,
    content.isLoading
  );

  return (
    <ContentState
      data-testid={dataTestId}
      id={id}
      className={className}
      value={described?.description ?? null}
      isLoading={content.isLoading}
      error={content.error}
      errorTitle={"Could not read this file"}
      onRetry={previewService.retry}
      emptyTitle={"Nothing to show"}
      emptyDescription={"The selected file did not return a description."}
    >
      {(description: ArchiveFileDescription) =>
        renderDescription(description, { "data-testid": dataTestId, id, className })
      }
    </ContentState>
  );
}
