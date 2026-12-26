import { AssetTextureShape } from "@xrf/ipc/types/xrf-editor-core";

/**
 * Formats the length of a mip chain.
 *
 * @param levels - Levels the DDS header declares; one means no chain.
 * @returns The level count, or "no mips".
 */
export function formatMipmapLevels(levels: number): string {
  return levels > 1 ? `${levels} mips` : "no mips";
}

/**
 * Formats a texture's size, format and mip chain in one line.
 *
 * @param shape - Pixel layout the DDS header declares.
 * @returns The caption.
 */
export function describeTextureShape(shape: AssetTextureShape): string {
  return `${shape.width} x ${shape.height} · ${shape.format} · ${formatMipmapLevels(shape.mipmapLevels)}`;
}
