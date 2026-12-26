import { XrfApplicationError } from "@xrf/errors";
import { clamp } from "@xrf/math";

/**
 * Size of the header in bytes: the width and the height, each a little-endian `u32`.
 */
const HEADER_BYTES: number = 8;

/**
 * Decoded top mip level of a texture.
 */
export interface ITextureTexels {
  width: number;
  height: number;
  /** Rgba bytes, row major, in the file's row order. */
  data: Uint8Array;
}

/**
 * Parses the answer of `textures/read_texels`.
 *
 * @param bytes - Header with the size, then four bytes per texel.
 * @returns The texels, as a view over those bytes.
 * @throws {XrfApplicationError} When the byte length does not match the size in the header.
 */
export function readTextureTexels(bytes: ArrayBuffer): ITextureTexels {
  const header: DataView = new DataView(bytes, 0, HEADER_BYTES);
  const width: number = header.getUint32(0, true);
  const height: number = header.getUint32(4, true);

  if (bytes.byteLength !== HEADER_BYTES + width * height * 4) {
    throw new XrfApplicationError(
      `Texels of ${width} x ${height} cannot be ${bytes.byteLength - HEADER_BYTES} bytes long`
    );
  }

  return { data: new Uint8Array(bytes, HEADER_BYTES), height, width };
}

/**
 * Reads one texel in the range a shader reads, clamping its position into the level.
 *
 * @param texels - Level to read.
 * @param x - Column, from the left.
 * @param y - Row, from the top.
 * @returns Its four channels, each in `[0, 1]`.
 */
export function readTextureTexel(texels: ITextureTexels, x: number, y: number): [number, number, number, number] {
  const column: number = clamp(x, 0, texels.width - 1);
  const row: number = clamp(y, 0, texels.height - 1);
  const at: number = (row * texels.width + column) * 4;

  return [texels.data[at] / 255, texels.data[at + 1] / 255, texels.data[at + 2] / 255, texels.data[at + 3] / 255];
}
