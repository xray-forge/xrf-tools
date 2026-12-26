import { useInjection } from "@wirestate/react";
import { AssetTextureShape } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { PAN_ZOOM_FIT } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { PanZoomController } from "@xrf/ui/media/image-viewport";
import { PreviewFrame } from "@xrf/ui/media/preview-frame";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useEffect, useState } from "react";

import { describeTextureShape } from "@/core/assets/lib/texture-shape";
import { TextureSurface } from "@/core/textures/components/preview/TextureSurface";
import {
  describeTexturePreviewGap,
  ETexturePreviewMode,
  ITexturePreviewComparison,
  ITexturePreviewGap,
  ITexturePreviewOptions,
} from "@/core/textures/lib/texture-preview";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureViewService } from "@/core/textures/services/texture-view";

import { TextureImagePane } from "./TextureImagePane";

/**
 * URL key of the shown texture, fixed so each texture replaces the last one.
 */
const TEXTURE_PREVIEW_ASSET_KEY: string = "texture-preview";

/**
 * URL key of a comparison's second picture, separate so neither picture releases the other's URL.
 */
const TEXTURE_COMPARISON_ASSET_KEY: string = "texture-preview-comparison";

interface ITexturePreviewProps extends BaseComponentProps {
  /**
   * Another encoding of this texture to show beside it, or null to show the file alone.
   *
   * It is shown only beside the flat picture, never on the lit body.
   */
  comparison?: Nullable<ITexturePreviewComparison>;
}

/**
 * Selected texture, flat or on a lit body, optionally beside another encoding of itself.
 */
export function TexturePreview({
  "data-testid": dataTestId = "texture-preview",
  id,
  className,
  comparison = null,
}: ITexturePreviewProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const viewService: TextureViewService = useInjection(TextureViewService);

  const options: ITexturePreviewOptions = viewService.options;

  // Shared by both panes, so a compared pair pans and zooms together.
  const [panZoom] = useState<PanZoomController>(() => new PanZoomController());

  const isImage: boolean = options.mode === ETexturePreviewMode.IMAGE;
  const isReading: boolean = selectionService.selected.isLoading || (isImage && selectionService.preview.isLoading);
  const description: Nullable<TextureDescription> = selectionService.selected.value;

  // Reset per texture, not per picture URL, so re-encoding while zoomed in keeps the view.
  useEffect(() => panZoom.set(PAN_ZOOM_FIT), [panZoom, description?.reference]);

  if (selectionService.selected.error) {
    return (
      <ErrorState
        data-testid={dataTestId}
        id={id}
        className={className}
        title={"Could not read this texture"}
        description={selectionService.selected.error.message}
        onRetry={() => void selectionService.retry()}
      />
    );
  }

  if (!description && !isReading) {
    return (
      <EmptyState
        data-testid={dataTestId}
        id={id}
        className={className}
        title={"No texture open"}
        description={"Pick a texture in the tree to see it, and what its descriptor declares."}
      />
    );
  }

  if (isReading || !description) {
    return (
      <PreviewFrame data-testid={dataTestId} id={id} className={className} caption={"Reading…"}>
        <DelayedProgress label={"Reading texture…"} />
      </PreviewFrame>
    );
  }

  const shape: Nullable<AssetTextureShape> = description.base?.shape ?? null;
  const caption: string = shape ? describeTextureShape(shape) : description.reference;

  if (isImage && selectionService.preview.error) {
    return (
      <PreviewFrame data-testid={dataTestId} id={id} className={className} caption={caption}>
        <ErrorState
          title={"Could not show this texture"}
          description={selectionService.preview.error.message}
          onRetry={selectionService.retry}
        />
      </PreviewFrame>
    );
  }

  const gap: Nullable<ITexturePreviewGap> = describeTexturePreviewGap(
    options.mode,
    description.texture !== null,
    Boolean(shape && selectionService.preview.value)
  );

  if (comparison && isImage && !gap) {
    return (
      <div data-testid={dataTestId} id={id} className={cn("flex min-h-0 min-w-0 grow gap-2", className)}>
        <TextureImagePane
          data-testid={"texture-image-pane-current"}
          caption={`On disk — ${caption}`}
          alt={description.reference}
          assetKey={TEXTURE_PREVIEW_ASSET_KEY}
          preview={selectionService.preview}
          shape={shape}
          controller={panZoom}
        />

        <TextureImagePane
          data-testid={"texture-image-pane-comparison"}
          caption={`Would write — ${comparison.label}`}
          alt={`${description.reference} as ${comparison.label}`}
          assetKey={TEXTURE_COMPARISON_ASSET_KEY}
          preview={comparison.preview}
          shape={shape}
          controller={panZoom}
          hasControls={false}
        />
      </div>
    );
  }

  if (!gap && isImage) {
    return (
      <TextureImagePane
        data-testid={dataTestId}
        id={id}
        className={className}
        caption={caption}
        alt={description.reference}
        assetKey={TEXTURE_PREVIEW_ASSET_KEY}
        preview={selectionService.preview}
        shape={shape}
      />
    );
  }

  return (
    <PreviewFrame
      data-testid={dataTestId}
      id={id}
      className={className}
      caption={caption}
      // The checkerboard shows behind the lit surface; a gap needs no background.
      isCheckered={!gap}
    >
      {gap ? <EmptyState title={gap.title} description={gap.description} /> : <TextureSurface />}
    </PreviewFrame>
  );
}
