import { bytesToWholeMegabytes, megabytesToBytes } from "@xrf/format";
import { Nullable } from "@xrf/types";

export interface IResolvedArchiveVolumeSize {
  /** The ceiling a run is given, or null for volumes of any size. */
  bytes: Nullable<number>;
  /** The ceiling an empty field gives, in megabytes, or null for volumes of any size. */
  defaultMegabytes: Nullable<number>;
  error: Nullable<string>;
  /** The most a volume may be, or null where nothing limits it. */
  maxMegabytes: Nullable<number>;
}

/**
 * Resolves a per-run volume ceiling without changing the configured one.
 *
 * @param input - Ceiling in megabytes as typed in the form.
 * @param defaultBytes - Ceiling in bytes an empty or invalid input leaves, or null for volumes of any size.
 * @param maxBytes - The most a volume may be in bytes, zero before defaults arrive, or null for a format no engine
 *   limit holds for.
 * @returns The displayed limits, input error, and effective ceiling.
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
