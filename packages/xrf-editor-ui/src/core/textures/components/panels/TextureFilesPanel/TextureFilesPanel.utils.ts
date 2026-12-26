import { AssetTextureDescriptor } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";

import { getLocatedAsset } from "@/core/assets/lib/resolution";

/**
 * One of the three files of a bumped surface, with null parts for what these roots do not hold.
 */
export interface ITextureFile {
  label: string;
  asset: Nullable<XrayAsset>;
  descriptor: Nullable<AssetTextureDescriptor>;
}

/**
 * Lists the three files the engine binds for a texture.
 *
 * @param description - Texture as the backend resolved it.
 * @returns The base texture, the bump and its companion, in that order.
 */
export function selectBoundTextureFiles(description: TextureDescription): Array<ITextureFile> {
  const bump = description.material?.bump ?? null;

  return [
    { asset: description.texture, descriptor: description.base, label: "Texture" },
    { asset: bump ? getLocatedAsset(bump.bump.resolution) : null, descriptor: description.bump, label: "Bump" },
    {
      asset: bump ? getLocatedAsset(bump.companion.resolution) : null,
      descriptor: description.companion,
      label: "Bump#",
    },
  ];
}
