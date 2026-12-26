/**
 * Wraps a value into a period that starts at zero, as for a time of day or a bearing.
 *
 * @param value - Value, any number of periods either way.
 * @param period - Length of one period.
 * @returns The wrapped value, in `[0, period)` for a positive period.
 */
export function wrap(value: number, period: number): number {
  return ((value % period) + period) % period;
}
