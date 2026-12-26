import { Nullable } from "@xrf/types";

/**
 * String format of a stored value, including its default.
 */
export interface IStoredValueCodec<T> {
  /**
   * Reads the value; throwing counts as nothing stored.
   *
   * @param stored - Content of the key, or `null` when it is absent.
   * @returns The value, or the default when nothing usable is stored.
   */
  read(stored: Nullable<string>): T;
  /**
   * Serializes the value.
   *
   * @param value - Value to store.
   * @returns New content of the key, or `null` to clear it.
   */
  write(value: T): Nullable<string>;
}

/**
 * Creates a codec that stores a value as plain text.
 *
 * @param read - Reads the key's content, `null` when it is absent.
 * @param write - Serializes the value; `String` by default.
 * @returns The codec.
 */
export function textCodec<T>(
  read: (stored: Nullable<string>) => T,
  write: (value: T) => Nullable<string> = String
): IStoredValueCodec<T> {
  return { read, write };
}

/**
 * Creates a codec that stores a value as JSON.
 *
 * @param read - Reads the parsed value, `null` when nothing is stored.
 * @param write - Serializes the value; by default as JSON, with `null` clearing the key.
 * @returns The codec.
 */
export function jsonCodec<T>(
  read: (parsed: unknown) => T,
  write: (value: T) => Nullable<string> = (value: T) => (value === null ? null : JSON.stringify(value))
): IStoredValueCodec<T> {
  return { read: (stored: Nullable<string>) => read(stored === null ? null : JSON.parse(stored)), write };
}

/**
 * Creates a codec that stores a flag as `true` or `false`.
 *
 * @param fallback - Flag used when neither is stored.
 * @returns The codec.
 */
export function booleanCodec(fallback: boolean): IStoredValueCodec<boolean> {
  return textCodec((stored: Nullable<string>) => (stored === String(!fallback) ? !fallback : fallback));
}
