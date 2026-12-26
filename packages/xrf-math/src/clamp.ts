/**
 * Limits a value to a range.
 *
 * @param value - Value to limit.
 * @param min - Lower bound.
 * @param max - Upper bound, which wins when the two cross.
 * @returns The value, or the bound it passed.
 */
export function clamp(value: number, min: number, max: number): number {
  return Math.min(Math.max(value, min), max);
}

/**
 * Limits a value to the range from zero to one.
 *
 * @param value - Value to limit.
 * @returns The value, or the bound it passed.
 */
export function saturate(value: number): number {
  return clamp(value, 0, 1);
}
