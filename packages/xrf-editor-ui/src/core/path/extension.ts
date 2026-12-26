import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { getFoldedFileExtension } from "@xrf/path";
import { Nullable } from "@xrf/types";

/**
 * Known extensions by their lowercase spelling.
 */
const XRAY_EXTENSION_BY_SPELLING: ReadonlyMap<string, EXrayExtension> = new Map(
  Object.values(EXrayExtension).map((extension: EXrayExtension) => [extension as string, extension])
);

/**
 * Returns the known extension of a file name, or null for any other.
 *
 * @param name - Engine entry name or host file name, with `\` or `/` separators.
 */
export function getXrayExtension(name: string): Nullable<EXrayExtension> {
  return XRAY_EXTENSION_BY_SPELLING.get(getFoldedFileExtension(name)) ?? null;
}

/**
 * Appends `fallback` to a path whose extension the backend does not support.
 *
 * @param path - Path as a save dialog returned it.
 * @param supported - Extensions the backend supports.
 * @param fallback - Extension to append, without a dot.
 * @returns The path unchanged when its extension is supported.
 */
export function withSupportedExtension(
  path: string,
  supported: ReadonlyArray<EXrayExtension>,
  fallback: EXrayExtension
): string {
  const extension: Nullable<EXrayExtension> = getXrayExtension(path);

  return extension !== null && supported.includes(extension) ? path : `${path}.${fallback}`;
}
