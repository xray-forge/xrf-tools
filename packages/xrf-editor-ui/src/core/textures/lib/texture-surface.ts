import { AssetTextureShape } from "@xrf/ipc/types/xrf-editor-core";
import { ETextureSurfaceAlpha, ETextureSurfaceShape, TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";

import { getLocatedAsset } from "@/core/assets/lib/resolution";
import { ITextureTexels } from "@/core/textures/lib/texture-texels";

/**
 * Data the panels read of one texture, besides the body the renderer draws.
 */
export interface ITextureSurfaceFiles {
  /** Texels of the pair, or null when the material binds none or it could not be read. */
  bump: Nullable<ITextureBumpTexels>;
  /**
   * Width over height of the base file.
   */
  aspect: number;
}

/**
 * Label of each body.
 */
const SHAPE_LABELS: Record<ETextureSurfaceShape, string> = {
  [ETextureSurfaceShape.PLANE]: "Plane",
  [ETextureSurfaceShape.SPHERE]: "Sphere",
  [ETextureSurfaceShape.CUBE]: "Cube",
};

/**
 * Returns the label of a body.
 */
export function describeTextureSurfaceShape(shape: ETextureSurfaceShape): string {
  return SHAPE_LABELS[shape];
}

/**
 * Label of each way of reading alpha.
 */
const ALPHA_LABELS: Record<ETextureSurfaceAlpha, string> = {
  [ETextureSurfaceAlpha.IGNORED]: "Ignored",
  [ETextureSurfaceAlpha.CUT_OUT]: "Cut out",
  [ETextureSurfaceAlpha.BLENDED]: "Blended",
};

/**
 * Returns the label of a way of reading alpha.
 */
export function describeTextureSurfaceAlpha(alpha: ETextureSurfaceAlpha): string {
  return ALPHA_LABELS[alpha];
}

/**
 * Options of the lit surface.
 */
export interface ITextureSurfaceOptions {
  shape: ETextureSurfaceShape;
  /** Whether the bump pair shades the surface. */
  isNormalMapped: boolean;
  /**
   * Whether a light shades the surface.
   *
   * When off, the body is drawn under a flat ambient and matches the flat picture.
   */
  isLit: boolean;
  /** Repeats of the texture across the body, which make a tiling seam visible. */
  tiling: number;
  /** Way the body reads the texture's alpha. */
  alpha: ETextureSurfaceAlpha;
}

/**
 * Texels of both halves of a bump pair.
 */
export interface ITextureBumpTexels {
  bump: ITextureTexels;
  companion: ITextureTexels;
}

/**
 * Located files of both halves of a bump pair.
 */
export interface ITextureBumpAssets {
  /** `normal.gloss` file the declaration names. */
  bump: XrayAsset;
  /** `normal_error.height` file, the `#` companion. */
  companion: XrayAsset;
}

/**
 * Surface data before a texture is chosen or after it is dropped.
 */
export const EMPTY_TEXTURE_SURFACE: ITextureSurfaceFiles = { aspect: 1, bump: null };

/**
 * Returns the width over height of the base file, or 1 when its size is unknown.
 *
 * @param description - Texture as the backend resolved it.
 */
export function toTextureAspect(description: TextureDescription): number {
  const shape: Nullable<AssetTextureShape> = description.base?.shape ?? null;

  return shape && shape.height > 0 ? shape.width / shape.height : 1;
}

/**
 * Finds the two files of the bump pair the engine binds for a texture.
 *
 * It returns both halves or neither, since the decode samples both for every texel.
 *
 * @param description - Texture as the backend resolved it.
 * @returns The bump and its companion, or null when either is missing.
 */
export function selectTextureBumpAssets(description: TextureDescription): Nullable<ITextureBumpAssets> {
  // Null both for a file outside a game tree and for a texture that declares no pair.
  const bump = description.material?.bump ?? null;

  if (!bump) {
    return null;
  }

  const located: Nullable<XrayAsset> = getLocatedAsset(bump.bump.resolution);
  const companion: Nullable<XrayAsset> = getLocatedAsset(bump.companion.resolution);

  return located && companion ? { bump: located, companion } : null;
}
