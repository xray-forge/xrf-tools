import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

import { getLocatedAsset } from "@/core/assets/lib/resolution";
import { ETextureBumpPlane } from "@/core/textures/lib/texture-bump-plane";
import { ITextureSurfaceFiles } from "@/core/textures/lib/texture-surface";

/**
 * Tile of the panel: a plane, its name and a caption on how to read it.
 */
export interface ITextureChannelTile {
  plane: ETextureBumpPlane;
  label: string;
  caption: string;
}

/**
 * Tiles in display order: the two stored planes, then the three values reconstructed from them.
 */
export const TEXTURE_CHANNEL_TILES: ReadonlyArray<ITextureChannelTile> = [
  {
    plane: ETextureBumpPlane.BUMP,
    label: "Bump",
    caption: "normal.gloss as stored",
  },
  {
    plane: ETextureBumpPlane.COMPANION,
    label: "Bump#",
    caption: "error.height as stored",
  },
  {
    plane: ETextureBumpPlane.NORMAL,
    label: "Normal",
    caption: "reconstructed, in the unit range",
  },
  {
    plane: ETextureBumpPlane.GLOSS,
    label: "Gloss",
    caption: "reconstructed from the bump's red",
  },
  {
    plane: ETextureBumpPlane.HEIGHT,
    label: "Height",
    caption: "stored in alpha; the deferred loader reads the z error instead",
  },
];

/**
 * Aspect ratio of a tile before a pair is read.
 */
const SQUARE: string = "1 / 1";

/**
 * Returns the proportions of the pair being drawn, as a css aspect ratio.
 *
 * @param files - Files read for the surface, or null before the first read.
 * @returns The aspect ratio of a tile, square without a pair.
 */
export function toTextureChannelAspect(files: Nullable<ITextureSurfaceFiles>): string {
  const { width = 0, height = 0 } = files?.bump?.bump ?? {};

  return width && height ? `${width} / ${height}` : SQUARE;
}

/**
 * Explains why the tiles cannot be drawn.
 *
 * @param description - Texture as the backend resolved it, or null when none is open.
 * @param files - Files read for its surface.
 * @param isReading - Whether that read is still in progress.
 * @returns Text to show instead of the tiles, or null when they can be drawn.
 */
export function describeTextureChannelsGap(
  description: Nullable<TextureDescription>,
  files: Nullable<ITextureSurfaceFiles>,
  isReading: boolean
): Nullable<string> {
  if (!description) {
    return "No texture selected. The planes of its bump pair show here.";
  }

  const bump = description.material?.bump ?? null;

  if (!bump) {
    return description.material
      ? "This texture declares no bump pair, so there are no planes to read."
      : "This file sits outside a game tree, so no bump pair was resolved for it.";
  }

  if (isReading) {
    return "Reading the pair…";
  }

  if (files?.bump) {
    return null;
  }

  const missing: Array<string> = [
    getLocatedAsset(bump.bump.resolution) ? null : bump.bump.reference,
    getLocatedAsset(bump.companion.resolution) ? null : bump.companion.reference,
  ].filter((it: Nullable<string>): it is string => it !== null);

  if (missing.length) {
    // The missing half is named, since it tells a typo in a descriptor from a file that was never shipped.
    return (
      `The declared pair is incomplete: ${missing.join(" and ")} was not found. ` +
      "The Files panel says where it looked."
    );
  }

  return "Both halves were found, but they could not be read. The Files panel says what each of them is.";
}
