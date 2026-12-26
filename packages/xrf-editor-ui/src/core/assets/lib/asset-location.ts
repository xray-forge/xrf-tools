import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { IEditorLocation } from "@xrf/ui/editor/toolbar";

import { describeAssetContainer } from "@/core/assets/lib/container";

/**
 * Returns the file an asset was read from, for a toolbar's location.
 *
 * For a packed asset it is the archive without the name inside it, which the editor's own header shows.
 *
 * @param asset - Located asset, or null when nothing is located.
 * @returns Its location, or null without an asset.
 */
export function toAssetLocation(asset: Nullable<XrayAsset>): Nullable<IEditorLocation> {
  if (!asset) {
    return null;
  }

  return { path: describeAssetContainer(asset.container) };
}
