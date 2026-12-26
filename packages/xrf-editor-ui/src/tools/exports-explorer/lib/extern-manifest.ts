import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";

import { withSupportedExtension } from "@/core/path/extension";
import { IFileFilter, toFormatFilters } from "@/core/path/file-filters";

/**
 * Formats of the extern manifest, in the order the save dialog offers them.
 */
export const EXTERN_MANIFEST_FORMATS: ReadonlyArray<EXrayExtension> = [
  EXrayExtension.JSON,
  EXrayExtension.XML,
  EXrayExtension.HTML,
];

/**
 * Format used when the chosen name has no extension the backend knows.
 */
export const DEFAULT_EXTERN_MANIFEST_FORMAT: EXrayExtension = EXrayExtension.JSON;

/**
 * Default name of the manifest, the one projects check in.
 */
export const DEFAULT_MANIFEST_NAME: string = `extern.${DEFAULT_EXTERN_MANIFEST_FORMAT}`;

/**
 * Filters of the save dialog, one per format.
 */
export const MANIFEST_FILTERS: Array<IFileFilter> = toFormatFilters(
  EXTERN_MANIFEST_FORMATS,
  (format: EXrayExtension) => `${format.toUpperCase()} manifest`
);

/**
 * Extensions the backend takes a format from.
 *
 * `htm` is accepted but not offered. Left out, a typed `.htm` name would become `.htm.json`.
 */
const SUPPORTED_EXTENSIONS: ReadonlyArray<EXrayExtension> = [...EXTERN_MANIFEST_FORMATS, EXrayExtension.HTM];

/**
 * Appends the default format's extension to a path whose own names no format.
 *
 * @param path - Path the save dialog returned.
 * @returns The path as given when its extension names a format, otherwise with `.json` appended.
 */
export function withExternManifestExtension(path: string): string {
  return withSupportedExtension(path, SUPPORTED_EXTENSIONS, DEFAULT_EXTERN_MANIFEST_FORMAT);
}
