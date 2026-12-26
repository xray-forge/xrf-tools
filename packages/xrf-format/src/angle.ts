/**
 * Sign written after an angle in degrees.
 */
export const DEGREE_SIGN: string = "°";

/**
 * Formats an angle in degrees.
 *
 * @param value - Angle in degrees.
 * @param digits - Fixed decimal places, none by default.
 * @returns The angle with its sign.
 */
export function formatDegrees(value: number, digits: number = 0): string {
  return `${value.toFixed(digits)}${DEGREE_SIGN}`;
}
