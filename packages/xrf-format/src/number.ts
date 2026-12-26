import { Nullable } from "@xrf/types";

/**
 * Placeholder for a value that is absent or not a finite number.
 */
export const ABSENT_VALUE: string = "—";

/**
 * Formats a number, showing a fallback when it is absent or not finite.
 *
 * A Rust `f32` crosses the IPC boundary as `number | null`, null when it is not finite, and game data does hold such
 * values.
 *
 * @param value - Value to format, possibly absent.
 * @param digits - Fixed decimal places to render.
 * @param fallback - Text shown when there is no number.
 * @returns The formatted value, or the fallback.
 */
export function formatNumber(value: Nullable<number>, digits: number, fallback: string = ABSENT_VALUE): string {
  return value === null || !Number.isFinite(value) ? fallback : value.toFixed(digits);
}

/**
 * Formats a fraction as a percentage.
 *
 * @param value - Fraction, where `1` is the whole.
 * @param digits - Fixed decimal places, none by default.
 * @returns The percentage with its sign.
 */
export function formatPercent(value: number, digits: number = 0): string {
  return `${(value * 100).toFixed(digits)}%`;
}

/**
 * Formats a count with its thousands grouped by commas, regardless of the machine's locale.
 *
 * @param value - Count to format.
 * @returns The grouped count.
 */
export function formatCount(value: number): string {
  return value.toLocaleString("en-US");
}
