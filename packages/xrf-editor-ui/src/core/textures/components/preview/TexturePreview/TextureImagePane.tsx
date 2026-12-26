import { AsyncState } from "@xrf/async";
import { AssetTextureShape } from "@xrf/ipc/types/xrf-editor-core";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { ImageViewport, PanZoomController } from "@xrf/ui/media/image-viewport";
import { PreviewFrame } from "@xrf/ui/media/preview-frame";
import { ReactElement } from "react";

import { useAssetUrl } from "@/core/assets/lib/use-asset-url";

interface ITextureImagePaneProps extends BaseComponentProps {
  /** Text of the bar beneath the picture. */
  caption: string;
  alt: string;
  /** Key the picture's URL is held under, unique to this pane. */
  assetKey: string;
  /** Picture as PNG bytes. */
  preview: AsyncState<Nullable<ArrayBuffer>>;
  /** Size of the picture, by which the viewport is laid out. */
  shape: Nullable<AssetTextureShape>;
  /** Pan and zoom of the pane, shared with the pane it is compared against. */
  controller?: PanZoomController;
  hasControls?: boolean;
}

/**
 * Captioned picture in the preview area.
 *
 * It does not own its pan, so two panes comparing encodings can move together.
 */
export function TextureImagePane({
  "data-testid": dataTestId = "texture-image-pane",
  id,
  className,
  caption,
  alt,
  assetKey,
  preview,
  shape,
  controller,
  hasControls,
}: ITextureImagePaneProps): ReactElement {
  const url: Nullable<string> = useAssetUrl(assetKey, preview.value);

  return (
    <PreviewFrame data-testid={dataTestId} id={id} className={className} caption={caption} isCheckered={false}>
      {preview.error ? <ErrorState title={"Could not show this encoding"} description={preview.error.message} /> : null}

      {!preview.error && (preview.isLoading || !url || !shape) ? (
        <DelayedProgress label={`Reading ${caption}…`} />
      ) : null}

      {!preview.error && url && shape ? (
        <ImageViewport
          alt={alt}
          src={url}
          width={shape.width}
          height={shape.height}
          controller={controller}
          hasControls={hasControls}
        />
      ) : null}
    </PreviewFrame>
  );
}
