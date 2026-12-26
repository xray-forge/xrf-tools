export const BYTES_PER_KILOBYTE: number = 1024;
export const BYTES_PER_MEGABYTE: number = 1024 * BYTES_PER_KILOBYTE;

/**
 * Converts a byte count to megabytes, unrounded.
 */
export function bytesToMegabytes(bytes: number): number {
  return bytes / BYTES_PER_MEGABYTE;
}

/**
 * Converts a megabyte count to bytes.
 */
export function megabytesToBytes(megabytes: number): number {
  return megabytes * BYTES_PER_MEGABYTE;
}

/**
 * Converts a byte count to megabytes, rounded to a whole number.
 */
export function bytesToWholeMegabytes(bytes: number): number {
  return Math.round(bytesToMegabytes(bytes));
}
