import { formatBytes } from "@xrf/format";
import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { getAssetContainerSource, isLooseContainer } from "@/core/assets/lib/container";
import { formatMipmapLevels } from "@/core/assets/lib/texture-shape";

interface IAssetTextureDetailsProps extends BaseComponentProps {
  asset: XrayAsset;
  /** Header facts of the file; absent when it could not be described, so no size is shown. */
  descriptor?: Nullable<AssetTextureDescriptor>;
}

/**
 * Location and header facts of a texture file, for inspection panels.
 */
export function AssetTextureDetails({
  "data-testid": dataTestId,
  id,
  className,
  asset,
  descriptor,
}: IAssetTextureDetailsProps): ReactElement {
  const shape = descriptor?.shape;

  return (
    <div data-testid={dataTestId} id={id} className={className}>
      <EditorPanelProperty label={"Path"} value={asset.logicalPath} isMonospace />
      <EditorPanelProperty
        label={isLooseContainer(asset.container) ? "Root" : "Archive"}
        value={getAssetContainerSource(asset.container)}
        isMonospace
      />
      {descriptor ? <EditorPanelProperty label={"Size"} value={formatBytes(descriptor.size)} /> : null}
      {shape ? (
        <>
          <EditorPanelProperty label={"Dimensions"} value={`${shape.width} × ${shape.height}`} />
          <EditorPanelProperty label={"Format"} value={shape.format} />
          <EditorPanelProperty label={"Mipmaps"} value={formatMipmapLevels(shape.mipmapLevels)} />
        </>
      ) : descriptor ? (
        <EditorPanelProperty label={"Format"} value={"Header unreadable"} />
      ) : null}
    </div>
  );
}
