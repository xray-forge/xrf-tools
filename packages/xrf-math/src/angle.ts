/**
 * Converts an angle to degrees.
 *
 * @param radians - Angle in radians.
 * @returns The angle in degrees.
 */
export function toDegrees(radians: number): number {
  return (radians * 180) / Math.PI;
}

/**
 * Converts an angle to radians.
 *
 * @param degrees - Angle in degrees.
 * @returns The angle in radians.
 */
export function toRadians(degrees: number): number {
  return (degrees * Math.PI) / 180;
}
