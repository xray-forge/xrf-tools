import { AsyncState } from "@xrf/async";
import { ETextureSurfaceAlpha, ETextureSurfaceShape } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

import { ITextureSurfaceOptions } from "@/core/textures/lib/texture-surface";

/**
 * Way the preview shows a texture.
 */
export enum ETexturePreviewMode {
  /** Decoded picture, flat and face on. */
  IMAGE = "image",
  /** Texture on a lit body, shaded as the engine shades it. */
  SURFACE = "surface",
}

/**
 * Preview options the toolbar sets, kept for whichever texture is open.
 */
export interface ITexturePreviewOptions extends ITextureSurfaceOptions {
  mode: ETexturePreviewMode;
}

/**
 * Tiling counts the preview offers.
 */
export const TEXTURE_TILING_STEPS: ReadonlyArray<number> = [1, 2, 4];

/**
 * Default preview options.
 */
export const DEFAULT_TEXTURE_PREVIEW_OPTIONS: ITexturePreviewOptions = {
  alpha: ETextureSurfaceAlpha.IGNORED,
  isNormalMapped: true,
  isLit: true,
  mode: ETexturePreviewMode.IMAGE,
  shape: ETextureSurfaceShape.PLANE,
  tiling: 1,
};

/**
 * Second encoding shown beside the texture, to preview what writing it would change.
 */
export interface ITexturePreviewComparison {
  /** Name of the encoding, shown in its caption. */
  label: string;
  /** Encoded texture, decoded to PNG. */
  preview: AsyncState<Nullable<ArrayBuffer>>;
}

/**
 * Message shown when a texture cannot be drawn.
 */
export interface ITexturePreviewGap {
  title: string;
  description: string;
}

/**
 * Message for a descriptor without a texture, which the engine still reads.
 */
const DESCRIPTOR_ONLY: ITexturePreviewGap = {
  title: "Descriptor only",
  description:
    "No texture sits beside this descriptor. The engine reads the descriptor either way, and the panels show what " +
    "it declares.",
};

/**
 * Explains why a texture cannot be drawn in the chosen mode.
 *
 * The flat picture needs the backend's decode, while the lit body needs only a file the renderer can read.
 *
 * @param mode - Mode of the preview.
 * @param hasTexture - Whether a texture file exists beside the descriptor.
 * @param hasDecodedImage - Whether the backend decoded a picture of it.
 * @returns The message, or null when the texture can be drawn.
 */
export function describeTexturePreviewGap(
  mode: ETexturePreviewMode,
  hasTexture: boolean,
  hasDecodedImage: boolean
): Nullable<ITexturePreviewGap> {
  if (!hasTexture) {
    return DESCRIPTOR_ONLY;
  }

  if (mode === ETexturePreviewMode.IMAGE && !hasDecodedImage) {
    return {
      title: "Preview unavailable",
      description:
        "This texture is a layout the backend cannot decode. Its descriptor is still read, beside this, and the lit " +
        "surface may still draw it.",
    };
  }

  return null;
}
