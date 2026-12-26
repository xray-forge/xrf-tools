/**
 * Formats a 32-bit word in upper-case hex.
 *
 * @param value - Word to format, read as unsigned.
 * @param digits - Digits to pad it to, none by default.
 * @returns The word, such as `0x0000FF00`.
 */
export function formatHex(value: number, digits: number = 0): string {
  return `0x${(value >>> 0).toString(16).padStart(digits, "0").toUpperCase()}`;
}
