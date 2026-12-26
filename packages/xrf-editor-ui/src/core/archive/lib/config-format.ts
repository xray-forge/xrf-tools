import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";

import { withSupportedExtension } from "@/core/path/extension";
import { IFileFilter, toFormatFilters } from "@/core/path/file-filters";

/**
 * Formats an archive configuration can be written in, in the order the save dialog offers them.
 */
export const ARCHIVE_CONFIG_EXTENSIONS: ReadonlyArray<EXrayExtension> = [EXrayExtension.LTX, EXrayExtension.JSON];

/**
 * Filters of the save dialog, one per format.
 */
export const ARCHIVE_CONFIG_EXPORT_FILTERS: Array<IFileFilter> = toFormatFilters(
  ARCHIVE_CONFIG_EXTENSIONS,
  (format: EXrayExtension) => format
);

/**
 * Extension given to a configuration saved under a bare name.
 */
export const DEFAULT_ARCHIVE_CONFIG_EXTENSION: EXrayExtension = EXrayExtension.LTX;

/**
 * Appends the default extension when the path has no supported one.
 *
 * @param path - Export path, as the save dialog returned it.
 * @returns Path with a supported extension.
 */
export function withArchiveConfigExtension(path: string): string {
  return withSupportedExtension(path, ARCHIVE_CONFIG_EXTENSIONS, DEFAULT_ARCHIVE_CONFIG_EXTENSION);
}
