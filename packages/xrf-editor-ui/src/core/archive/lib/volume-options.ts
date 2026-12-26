import { BYTES_PER_MEGABYTE } from "@xrf/format";
import { EArchiveVolumeFormat } from "@xrf/ipc/types/xrf-archive";
import { EArchiveVolumeExtension } from "@xrf/ipc/types/xrf-archive-pack";

/**
 * File extension stem of each volume extension, mirroring `ArchiveVolumeExtension::as_str`.
 *
 * A volume of a larger set adds its index to the stem, as in `<name>.db0`.
 */
export const ARCHIVE_VOLUME_SUFFIX: Readonly<Record<EArchiveVolumeExtension, string>> = {
  [EArchiveVolumeExtension.DB]: "db",
  [EArchiveVolumeExtension.XDB]: "xdb",
  [EArchiveVolumeExtension.XRFDB]: "xrfdb",
};

/**
 * Volume format of each extension, mirroring `ArchiveVolumeExtension::get_format`.
 */
export const ARCHIVE_VOLUME_FORMAT: Readonly<Record<EArchiveVolumeExtension, EArchiveVolumeFormat>> = {
  [EArchiveVolumeExtension.DB]: EArchiveVolumeFormat.DB,
  [EArchiveVolumeExtension.XDB]: EArchiveVolumeFormat.DB,
  [EArchiveVolumeExtension.XRFDB]: EArchiveVolumeFormat.XRFDB,
};

/**
 * Maximum size in bytes of a `.db` volume that an unmodified engine opens, mirroring
 * `ArchiveVolumeSettings::VOLUME_SIZE_MAX`. An `.xrfdb` volume has no such limit.
 */
export const ARCHIVE_DB_VOLUME_SIZE_MAX: number = 1900 * BYTES_PER_MEGABYTE;

/**
 * Number of volume indices a dialog filter lists per stem.
 *
 * A filter lists exact extensions, while the writer numbers volumes without a limit. A hundred volumes at the default
 * size hold 190 GB, more than any game tree; a larger set opens through `All files`.
 */
export const VOLUME_INDEX_COUNT: number = 100;

/**
 * Every extension a volume set can have, for the dialog filters.
 *
 * It includes the stem without an index, which a set of one volume is written with.
 */
export const ARCHIVE_VOLUME_FILE_EXTENSIONS: ReadonlyArray<string> = Object.values(ARCHIVE_VOLUME_SUFFIX).flatMap(
  (suffix: string) => [suffix, ...Array.from({ length: VOLUME_INDEX_COUNT }, (_, index: number) => `${suffix}${index}`)]
);
