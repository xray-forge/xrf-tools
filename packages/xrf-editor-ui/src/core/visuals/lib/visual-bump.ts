import { XrayMaterialDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { VisualTextureDependency } from "@xrf/ipc/types/xrf-visual";
import { Nullable } from "@xrf/types";

import { getLocatedAsset } from "@/core/assets/lib/resolution";
import { EVisualTextureState } from "@/core/visuals/lib/visual-texture";

/**
 * Bump pair of a submesh, as the logical paths of its two files.
 */
export interface ILoadableBump {
  submeshIndex: number;
  bump: string;
  companion: string;
}

/**
 * Status of a submesh's bump pair, with a state for each half, since one half can fail alone.
 */
export interface IVisualBumpStatus {
  submeshIndex: number;
  bump: EVisualTextureState;
  companion: EVisualTextureState;
  /** Failure reason when either half is `FAILED`, otherwise null. */
  reason: Nullable<string>;
}

/**
 * Lists the submeshes whose material has a bump pair with both files located.
 *
 * A pair with a missing half is left out, as the engine then draws its placeholder instead.
 *
 * @param textures - Texture references of the model, resolved or not.
 * @param materials - Materials of the model, keyed by texture reference.
 * @returns Bump pairs by submesh.
 */
export function toLoadableBumps(
  textures: Array<VisualTextureDependency>,
  materials: Record<string, XrayMaterialDescriptor>
): Array<ILoadableBump> {
  return textures.flatMap((texture) => {
    const bump = materials[texture.reference]?.bump;

    if (!bump) {
      return [];
    }

    const located: Nullable<XrayAsset> = getLocatedAsset(bump.bump.resolution);
    const companion: Nullable<XrayAsset> = getLocatedAsset(bump.companion.resolution);

    return located && companion
      ? [{ submeshIndex: texture.submeshIndex, bump: located.logicalPath, companion: companion.logicalPath }]
      : [];
  });
}
