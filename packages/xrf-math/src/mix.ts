/**
 * Interpolates linearly between two values.
 *
 * @param from - Value at a share of zero.
 * @param to - Value at a share of one.
 * @param share - Position between them; outside zero to one it extrapolates.
 * @returns The interpolated value.
 */
export function mix(from: number, to: number, share: number): number {
  return from + (to - from) * share;
}
