import { BYTES_PER_MEGABYTE } from "@xrf/format";
import { EArchiveVolumeFormat } from "@xrf/ipc/types/xrf-archive";
import { EArchiveVolumeExtension } from "@xrf/ipc/types/xrf-archive-pack";

/**
 * The extension a volume actually carries, mirroring `ArchiveVolumeExtension::as_str`.
 *
 * The vocabulary declares no member for them: a volume is `<name>.db0`, so what is stored here is an extension
 * stem the writer completes with an index rather than a spelling a file ever carries whole.
 */
export const ARCHIVE_VOLUME_SUFFIX: Readonly<Record<EArchiveVolumeExtension, string>> = {
  [EArchiveVolumeExtension.DB]: "db",
  [EArchiveVolumeExtension.XDB]: "xdb",
  [EArchiveVolumeExtension.XRFDB]: "xrfdb",
};

/**
 * The format each extension writes, mirroring `ArchiveVolumeExtension::get_format`.
 */
export const ARCHIVE_VOLUME_FORMAT: Readonly<Record<EArchiveVolumeExtension, EArchiveVolumeFormat>> = {
  [EArchiveVolumeExtension.DB]: EArchiveVolumeFormat.DB,
  [EArchiveVolumeExtension.XDB]: EArchiveVolumeFormat.DB,
  [EArchiveVolumeExtension.XRFDB]: EArchiveVolumeFormat.XRFDB,
};

/**
 * The largest `.db` volume an unmodified engine opens, mirroring `ArchiveVolumeSettings::VOLUME_SIZE_MAX`. An `.xrfdb`
 * volume has no such limit.
 */
export const ARCHIVE_DB_VOLUME_SIZE_MAX: number = 1900 * BYTES_PER_MEGABYTE;

/**
 * How many indexed volumes a dialog offers per stem: every two-digit index.
 *
 * The writer numbers volumes without a limit (`ArchivePackConfig::volume_name`) and the reader takes any `db*`,
 * `xdb*` or `xrfdb*` (`ArchiveDescriptor::is_volume_path`), but a dialog filter lists spellings, not patterns. A
 * hundred volumes at the default size is 190 GB, past any game tree; a set past it opens through `All files`.
 */
export const VOLUME_INDEX_COUNT: number = 100;

/**
 * Every file name suffix a published volume set can carry, for the dialog filters that browse one.
 *
 * The unindexed stem is offered too, because a set small enough to fit one volume is written without an index.
 */
export const ARCHIVE_VOLUME_FILE_EXTENSIONS: ReadonlyArray<string> = Object.values(ARCHIVE_VOLUME_SUFFIX).flatMap(
  (suffix: string) => [suffix, ...Array.from({ length: VOLUME_INDEX_COUNT }, (_, index: number) => `${suffix}${index}`)]
);
