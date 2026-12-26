import { EXrayResolution, XrayResolution } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";

import { getLocatedAsset } from "@/core/assets/lib/resolution";

/**
 * State of a submesh's texture in the viewport.
 */
export enum EVisualTextureState {
  /** No texture declared, which is normal for a skeleton's own record. */
  ABSENT = "absent",
  /** Not read by the renderer yet. */
  LOADING = "loading",
  /** Drawn, uploaded in the file's own layout. */
  APPLIED = "applied",
  /**
   * Drawn after expansion to 8 bits per channel, because the GPU cannot sample the file's layout. It takes the memory
   * of raw pixels, not of blocks.
   */
  DECODED = "decoded",
  /** Located, but in a format that neither the renderer nor the backend can read. */
  UNSUPPORTED_FORMAT = "unsupportedFormat",
  /** Not located: nothing could be searched, or neither the reference nor the engine's dummy was found. */
  UNRESOLVED = "unresolved",
  /** Located but not readable, or an invalid reference. */
  FAILED = "failed",
}

/**
 * Status of a submesh's texture.
 */
export interface IVisualTextureStatus {
  submeshIndex: number;
  state: EVisualTextureState;
  /** Failure reason when the renderer reported one, otherwise null. */
  reason: Nullable<string>;
}

/**
 * Returns the state of a texture before the renderer reads it.
 *
 * A rejected reference is a failure, not a missing file, because the name in the mesh header is invalid.
 */
export function toInitialTextureState(resolution: XrayResolution): EVisualTextureState {
  if (getLocatedAsset(resolution)) {
    return EVisualTextureState.LOADING;
  }

  return resolution.kind === EXrayResolution.REJECTED ? EVisualTextureState.FAILED : EVisualTextureState.UNRESOLVED;
}
