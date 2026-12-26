/**
 * Returns whether a value is an object that can be read by key, neither null nor an array.
 *
 * @param value - Any value, such as parsed JSON.
 */
export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
