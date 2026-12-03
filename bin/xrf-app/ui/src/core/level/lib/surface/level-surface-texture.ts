import { Nullable } from "@xrf/types";

/**
 * What became of one texture a shader table entry dresses with.
 *
 * The entry says what the level asked for; this says what the renderer got. The two part company often enough that
 * reading the first alone explains nothing: a surface whose file could not be read is drawn from a checker, and a
 * checker multiplied into a wall is a rectangle that looks like a blending fault and is not one.
 */
export enum ETextureResidency {
  /** Uploaded: the surface is drawn from the file the level names. */
  RESIDENT = "resident",
  /** Asked for: the renderer is fetching the file, and draws nothing with it until it is up. */
  LOADING = "loading",
  /** A checker stands in, because the file could not be read. */
  FALLBACK = "fallback",
  /** Held unread on purpose, until a mode that reads it draws: no problem, and not uploaded either. */
  NOT_RESIDENT = "not-resident",
  /** Never asked for, because no resident sector names it yet. */
  UNREQUESTED = "unrequested",
}

/** One texture of an entry, and what the renderer had to draw from. */
export interface ILevelSurfaceTexture {
  /** The reference as the shader table spells it. */
  reference: string;
  state: ETextureResidency;
  /** Why there is no texture, for the one state that has a reason. */
  reason: Nullable<string>;
  /** How it was uploaded, described where it was uploaded rather than read off the texture here. */
  upload: Nullable<string>;
}

/**
 * What one texture of an entry is called in a panel, quiet where there is nothing to report.
 *
 * @param texture - What became of the texture.
 * @returns The reference, and what happened to it where that is not simply that it arrived.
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
