/**
 * Red, green and blue, each from zero to one.
 */
export type TRawColor = [number, number, number];

/**
 * Converts a colour number to raw channels.
 *
 * @param hex - Colour as `0xrrggbb`.
 * @returns The red, green and blue channels.
 */
export function toRawColor(hex: number): TRawColor {
  return [((hex >> 16) & 0xff) / 255, ((hex >> 8) & 0xff) / 255, (hex & 0xff) / 255];
}

/**
 * Parses a CSS hex colour.
 *
 * @param color - Colour as `#rrggbb`.
 * @returns The colour as the number `0xrrggbb`.
 */
export function parseHexColor(color: string): number {
  return Number.parseInt(color.slice(1), 16);
}
