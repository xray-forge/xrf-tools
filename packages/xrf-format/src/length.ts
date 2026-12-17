import { formatNumber } from "#/number";

/**
 * Formats a length too short to read in metres.
 *
 * @param metres - The length in metres, as the engine and the renderer hold every length.
 * @param digits - Fixed decimal places to render, none by default.
 * @returns The length in centimetres with its unit, ready to read.
 */
export function formatCentimetres(metres: number, digits: number = 0): string {
  return `${formatNumber(metres * 100, digits)} cm`;
}
