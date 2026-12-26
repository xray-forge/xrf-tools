import { formatNumber } from "#/number";

/**
 * Formats a short length in centimetres.
 *
 * @param metres - Length in metres.
 * @param digits - Fixed decimal places, none by default.
 * @returns The length with its unit.
 */
export function formatCentimetres(metres: number, digits: number = 0): string {
  return `${formatNumber(metres * 100, digits)} cm`;
}
