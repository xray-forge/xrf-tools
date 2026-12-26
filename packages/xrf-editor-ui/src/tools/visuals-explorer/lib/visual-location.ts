import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { IEditorLocation } from "@xrf/ui/editor/toolbar";

import { toAssetLocation } from "@/core/assets/lib/asset-location";

/**
 * Returns the location of a single open visual: its file, or the archive that holds it.
 *
 * @param source - Source of the open visual.
 * @param assets - Assets of the browsed roots, with their locations on disk.
 * @returns The location, or null when nothing is open or the asset is not listed.
 */
export function toVisualLocation(
  source: Nullable<AssetSource>,
  assets: ReadonlyArray<XrayAsset>
): Nullable<IEditorLocation> {
  if (!source) {
    return null;
  }

  if (source.kind === EAssetSource.FILE) {
    return { path: source.path };
  }

  return toAssetLocation(assets.find((asset) => asset.logicalPath === source.logicalPath) ?? null);
}

/**
 * Returns the location shown in the toolbar's breadcrumb: the browsed roots, or else the open visual's own.
 *
 * @param rootsLabel - Browsed roots on one line, or null when nothing is browsed.
 * @param source - Source of the open visual.
 * @param assets - Assets of the browsed roots, with their locations on disk.
 * @returns The location, or null when there is none to show.
 */
export function toVisualSessionLocation(
  rootsLabel: Nullable<string>,
  source: Nullable<AssetSource>,
  assets: ReadonlyArray<XrayAsset>
): Nullable<IEditorLocation> {
  return rootsLabel ? { path: rootsLabel } : toVisualLocation(source, assets);
}
