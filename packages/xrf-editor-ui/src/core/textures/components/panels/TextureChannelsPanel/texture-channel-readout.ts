import { clamp } from "@xrf/math";

import { decodeXrayBumpTexel, IMaterialBumpTexel } from "@/core/materials/lib/material-bump-texel";
import { ITextureBumpTexels } from "@/core/textures/lib/texture-surface";
import { readTextureTexel } from "@/core/textures/lib/texture-texels";

/**
 * Decimals of a reconstructed value, enough to show a quantisation step.
 */
const DECIMALS: number = 3;

/**
 * Position of a texel in the file's own coordinates.
 */
export interface ITextureTexelPosition {
  x: number;
  y: number;
}

/**
 * Formatted values of one texel of a pair: the stored bytes and the values the engine reconstructs.
 */
export interface ITextureTexelReadout {
  position: string;
  /** Four stored bytes of the bump. */
  bump: string;
  /** Four stored bytes of the companion. */
  companion: string;
  /** Signed tangent-space normal the engine reconstructs. */
  normal: string;
  gloss: string;
  height: string;
}

/**
 * Reads one texel of a bump pair, as stored and as the engine decodes it with {@link decodeXrayBumpTexel}.
 *
 * @param texels - Both halves of the pair.
 * @param position - Texel to read, in the file's own coordinates.
 * @returns The formatted values.
 */
export function describeTextureTexel(
  texels: ITextureBumpTexels,
  position: ITextureTexelPosition
): ITextureTexelReadout {
  const bump: [number, number, number, number] = readTextureTexel(texels.bump, position.x, position.y);
  const companion: [number, number, number, number] = readTextureTexel(texels.companion, position.x, position.y);
  const decoded: IMaterialBumpTexel = decodeXrayBumpTexel(bump, companion);

  return {
    bump: describeBytes(bump),
    companion: describeBytes(companion),
    gloss: decoded.gloss.toFixed(DECIMALS),
    height: decoded.height.toFixed(DECIMALS),
    normal: decoded.normal.map((it: number) => it.toFixed(DECIMALS)).join(", "),
    position: `${position.x}, ${position.y} of ${texels.bump.width} x ${texels.bump.height}`,
  };
}

/**
 * Finds the texel under a pointer from its position on a tile, which draws the whole plane.
 *
 * @param texels - Both halves of the pair, for the plane's size.
 * @param across - Fraction of the tile's width, from 0 at the left.
 * @param down - Fraction of the tile's height, from 0 at the top.
 * @returns The texel, clamped into the plane for a pointer on the far edge.
 */
export function toTextureTexelPosition(
  texels: ITextureBumpTexels,
  across: number,
  down: number
): ITextureTexelPosition {
  return {
    x: clamp(Math.floor(across * texels.bump.width), 0, texels.bump.width - 1),
    y: clamp(Math.floor(down * texels.bump.height), 0, texels.bump.height - 1),
  };
}

/**
 * Formats the channels of a texel as the bytes the file stores.
 */
function describeBytes(texel: ReadonlyArray<number>): string {
  return texel.map((it: number) => Math.round(it * 255)).join(", ");
}
