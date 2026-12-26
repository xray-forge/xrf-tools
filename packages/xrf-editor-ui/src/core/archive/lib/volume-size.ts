import { bytesToWholeMegabytes, megabytesToBytes } from "@xrf/format";
import { Nullable } from "@xrf/types";

export interface IResolvedArchiveVolumeSize {
  /** Maximum volume size of the run in bytes, or null for no limit. */
  bytes: Nullable<number>;
  /** Volume size an empty field gives, in megabytes, or null for no limit. */
  defaultMegabytes: Nullable<number>;
  error: Nullable<string>;
  /** Largest volume size allowed, in megabytes, or null for no limit. */
  maxMegabytes: Nullable<number>;
}

/**
 * Resolves the volume size of a run from the form's input.
 *
 * @param input - Volume size in megabytes, as typed.
 * @param defaultBytes - Volume size in bytes used for an empty or invalid input, or null for no limit.
 * @param maxBytes - Largest size allowed in bytes, zero before the defaults arrive, or null for a format without an
 *   engine limit.
 * @returns Resolved size, displayed limits and input error.
 */
export function resolveArchiveVolumeSize(
  input: string,
  defaultBytes: Nullable<number>,
  maxBytes: Nullable<number>
): IResolvedArchiveVolumeSize {
  const defaultMegabytes: Nullable<number> = defaultBytes === null ? null : bytesToWholeMegabytes(defaultBytes);
  const maxMegabytes: Nullable<number> = maxBytes === null ? null : bytesToWholeMegabytes(maxBytes);

  if (!input.trim()) {
    return { bytes: defaultBytes, defaultMegabytes, error: null, maxMegabytes };
  }

  const value: number = Number(input);

  if (!Number.isInteger(value) || value < 1 || (maxMegabytes !== null && value > maxMegabytes)) {
    return {
      bytes: defaultBytes,
      defaultMegabytes,
      error:
        maxMegabytes === null
          ? "Enter a whole number of 1 or more"
          : `Enter a whole number between 1 and ${maxMegabytes}`,
      maxMegabytes,
    };
  }

  return { bytes: megabytesToBytes(value), defaultMegabytes, error: null, maxMegabytes };
}
