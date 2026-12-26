import { Nullable } from "@xrf/types";

/**
 * State of a texture that a shader table entry uses.
 *
 * A texture that could not be read is drawn as a checker, which can look like a blending fault in the frame.
 */
export enum ETextureResidency {
  /** Uploaded from the level's file. */
  RESIDENT = "resident",
  /** Requested, and not drawn until its upload finishes. */
  LOADING = "loading",
  /** Replaced by a checker, because the file could not be read. */
  FALLBACK = "fallback",
  /** Left unread until a mode that uses it draws, which is not a problem. */
  NOT_RESIDENT = "not-resident",
  /** Not requested, because no resident sector uses it yet. */
  UNREQUESTED = "unrequested",
}

/**
 * Texture of a shader table entry with its state.
 */
export interface ILevelSurfaceTexture {
  /** Reference as the shader table spells it. */
  reference: string;
  state: ETextureResidency;
  /** Reason for a fallback, or null in every other state. */
  reason: Nullable<string>;
  /** Size, format and mip levels of an uploaded texture, or null. */
  upload: Nullable<string>;
}

/**
 * Formats a texture's reference with its state or upload details.
 */
export function describeLevelSurfaceTexture(texture: ILevelSurfaceTexture): string {
  switch (texture.state) {
    case ETextureResidency.FALLBACK:
      return `${texture.reference} · a checker stands in: ${texture.reason}`;

    case ETextureResidency.UNREQUESTED:
      return `${texture.reference} · not read yet`;

    case ETextureResidency.NOT_RESIDENT:
      return `${texture.reference} · held until an parallax occlusion or the height maps view reads it`;

    case ETextureResidency.LOADING:
      return `${texture.reference} · on its way`;

    default:
      return texture.upload ? `${texture.reference} · ${texture.upload}` : texture.reference;
  }
}
