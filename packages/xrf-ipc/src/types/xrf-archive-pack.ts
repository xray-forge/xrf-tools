// Auto-generated rust bindings. Do not edit it manually.

import { JobOutcome } from "#/types/xrf-job";

/** Result of extracting one directory. */
export type ArchiveExtractDirectoryResult = {
  prefix: string;
  destination: string;
  /** Whether the run finished or was cancelled between entries. */
  outcome: JobOutcome;
  extractedCount: number;
  size: number;
};

/** Result of extracting one file. */
export type ArchiveExtractResult = {
  name: string;
  destination: string;
  size: number;
};

/** Configuration of one packed volume set. */
export type ArchivePackConfig = {
  /** Root the archived names are relative to, normally a `gamedata` directory. */
  source: string;
  destination: string;
  /**
   * Base name of the volumes: `<name>.db` for one, `<name>.db0`, `<name>.db1` and so on for several, with the
   * configured extension.
   */
  name: string;
  includeFiles: Array<string>;
  includeDirectories: Array<ArchivePackDirectory>;
  excludeDirectories: Array<ArchivePackDirectory>;
  /** Extension patterns from `[options] exclude_exts`, matched against the extension with its dot. */
  excludeExtensions: Array<string>;
  /** Whether to apply the skip rules xrCompress hard-codes for editor and source leftovers. */
  isWithSkipList: boolean;
} & ArchiveVolumeSettings;

/** One `[include_folders]` or `[exclude_folders]` entry. */
export type ArchivePackDirectory = {
  path: string;
  isRecursive: boolean;
};

/** Entries of the `[header]` that chunk 666 stores in every volume. */
export type ArchivePackHeader = Array<ArchivePackHeaderEntry>;

/** One `[header]` key and its value, spelled as the engine reads them. */
export type ArchivePackHeaderEntry = {
  key: string;
  value: string;
};

/** Storage mode of file payloads. */
export enum EArchivePackMode {
  /**
   * Compresses a file where that saves enough: in a `.db` volume only files the engine expects compressed, in an
   * `.xrfdb` one any file.
   */
  COMPRESS = "Compress",
  /** Stores every file as read, like the `-store` flag of xrCompress. */
  STORE = "Store",
}

/** Every `EArchivePackMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchivePackMode = `${EArchivePackMode}`;

/** Result of one packing run. */
export type ArchivePackResult = {
  /**
   * Closed volumes, in mount order.
   *
   * After a forced run that stopped early these are complete files of an incomplete set. After any other unfinished
   * run the list is empty.
   */
  volumes: Array<string>;
  /**
   * Every volume path this run created, closed or not.
   *
   * Creating a volume replaces whatever stood at its path, so after a forced run that stopped early this names every
   * file it touched. Any other unfinished run removes its volumes, and the list is empty.
   */
  volumesOpened: Array<string>;
  /**
   * Whether the run finished or was cancelled between entries.
   *
   * A cancelled run leaves the destination as it found it unless it was forced; `volumes_opened` lists what a forced
   * run leaves.
   */
  outcome: JobOutcome;
  filesTotal: number;
  /** Files left out by the include, exclude, and skip rules. */
  filesSkipped: number;
  /** Textures among the skipped files that the built-in skip list left out, and that a mod may need. */
  texturesSkipped: number;
  filesStored: number;
  filesCompressed: number;
  /** Files that share an identical earlier payload and take only a descriptor row. */
  filesAliased: number;
  /** Total bytes of the selected source files. */
  sizeSource: number;
  /** Total bytes of the closed volumes, headers and descriptor tables included. */
  sizeWritten: number;
  /** Time of the whole run, the sum of the three phases below. */
  duration: number;
  /** Time spent walking the source tree. */
  collectDuration: number;
  /** Time spent reading, compressing, and writing the selected entries. */
  writeDuration: number;
  /** Time spent closing the last volume and naming the set. */
  finalizeDuration: number;
  /** Source bytes per second over the whole run, or zero when it took no measurable time. */
  speed: number;
};

/** One added or modified entry of a comparison. */
export type ArchivePatchChange = {
  /** Engine name: lower case with `\` separators, as `CLocatorAPI::Register` folds it. */
  name: string;
  class: ArchivePatchClass;
  base: ArchivePatchSide | null;
  target: ArchivePatchSide | null;
};

/** Kind of difference found for one entry. */
export enum EArchivePatchClass {
  /** Only the target has the entry. */
  ADDED = "added",
  /** Both sides have the entry with different payloads, and the patch carries the target's. */
  MODIFIED = "modified",
}

/** Every `EArchivePatchClass` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchivePatchClass = `${EArchivePatchClass}`;

/** Comparison roots, entry filters, and patch volume settings. */
export type ArchivePatchConfig = {
  /** Base of the comparison. An installation mounts in `fsgame.ltx` order, where later declarations win. */
  input: string;
  /**
   * Tree the patch delivers, or `None` to compare the archives of [`Self::input`] with its loose files.
   *
   * Naming the installation as both sides would find no difference, because its loose files win on both. Naming only
   * its `db\` directory would miss volumes in subdirectories.
   */
  target: string | null;
  destination: string;
  /**
   * Base name of the volumes: `<name>.db` for one, `<name>.db0`, `<name>.db1` and so on for several, with the
   * configured extension.
   */
  name: string;
  /** Logical path prefixes to compare, or everything when empty. */
  include: Array<string>;
  /** Logical path prefixes left out, even when [`Self::include`] covers them. */
  ignore: Array<string>;
  /** Extension patterns that leave a file out, such as `*.txt`, matched with the dot. */
  excludeExtensions: Array<string>;
} & ArchiveVolumeSettings;

/** Every `kind` the `ArchivePatchOrigin` union is told apart by, so a switch or a comparison names one. */
export enum EArchivePatchOrigin {
  /** Loose tree mounted at `root`. */
  DIRECTORY = "directory",
  /** Archive volume at `path`. */
  ARCHIVE = "archive",
}

/**
 * Volume or loose root that a comparison read entries from, listed once per report and referred to by index.
 *
 * Mirrors [`XrayAssetContainer`] without its `relative_path`, which differs per entry.
 */
export type ArchivePatchOrigin =
  /** Loose tree mounted at `root`. */
  | { kind: "directory"; root: string }
  /** Archive volume at `path`. */
  | { kind: "archive"; path: string };

/** Every `kind` the `ArchivePatchPublication` union is told apart by, so a switch or a comparison names one. */
export enum EArchivePatchPublication {
  /** Nothing was written, because the run only compared or was cancelled before publishing. */
  COMPARED = "compared",
  /** Nothing was written, because no entry was added or modified. */
  UNNECESSARY = "unnecessary",
  /** Volumes were written, or a write was started; the result says whether it finished. */
  PUBLISHED = "published",
}

/** Outcome of publishing a patch, serialized with a `kind` tag. */
export type ArchivePatchPublication =
  /** Nothing was written, because the run only compared or was cancelled before publishing. */
  | { kind: "compared" }
  /** Nothing was written, because no entry was added or modified. */
  | { kind: "unnecessary" }
  /** Volumes were written, or a write was started; the result says whether it finished. */
  | ({
      kind: "published";
    } & ArchivePackResult);

/** Result of comparing two sides and publishing the difference. */
export type ArchivePatchResult = {
  /** Whether the run finished or was cancelled. */
  outcome: JobOutcome;
  /** Entries only the target holds, which the patch carries. */
  added: Array<ArchivePatchChange>;
  /** Entries both sides hold with different payloads; the patch carries the target's. */
  modified: Array<ArchivePatchChange>;
  /** Number of entries that are equal on both sides. */
  unchanged: number;
  /** Volumes and loose roots the entries were read from, which [`crate::ArchivePatchSide::origin`] refers to by index. */
  origins: Array<ArchivePatchOrigin>;
  /**
   * Number of entry pairs for which a payload was read to compute a checksum, without the reads of the optional byte
   * comparison.
   */
  payloadsRead: number;
  /**
   * Total unpacked bytes of the added and modified target entries, known without writing. It equals the `size_source`
   * of a finished publication.
   */
  sizeCarried: number;
  /** Outcome of publishing the difference. */
  publication: ArchivePatchPublication;
  duration: number;
  /** Time spent mounting and comparing both sides. */
  compareDuration: number;
  /** Time spent writing volumes, or zero when none were written. */
  packDuration: number;
};

/** Origin and size of an entry on one side of a comparison. */
export type ArchivePatchSide = {
  /** Index into [`crate::ArchivePatchResult::origins`]. A path on every side would be most of a large report. */
  origin: number;
  /** Unpacked payload size in bytes, from the name table of an archive or the metadata of a loose file. */
  size: number;
};

/**
 * Result of unpacking a whole archive project.
 *
 * The paths are for display, formatted by `xrf_fs::format_path`: a name that is not valid Unicode loses characters, so
 * do not open files through them.
 */
export type ArchiveUnpackResult = {
  /** Paths of the project's volumes, for display. */
  archives: Array<string>;
  duration: number;
  /** Root the files were written under, for display. */
  destination: string;
  /**
   * Whether the run finished or was cancelled between entries.
   *
   * A cancelled run keeps the files it finished, so the destination holds a partial tree.
   */
  outcome: JobOutcome;
  /** Number of names in the project, directory rows included, whether or not the run reached them. */
  filesTotal: number;
  /** Number of files written. */
  filesUnpacked: number;
  prepareDuration: number;
  /** Total bytes of the files written. */
  unpackedSize: number;
  unpackDuration: number;
};

/** Extension of the written volumes, which decides their format and how the engine treats a missing header. */
export enum EArchiveVolumeExtension {
  DB = "Db",
  /** Engine volume that the engine reads as unencrypted even without a header. */
  XDB = "Xdb",
  /** Volume of any size with every kind of file compressed, read only by these tools and the native game. */
  XRFDB = "Xrfdb",
}

/** Every `EArchiveVolumeExtension` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchiveVolumeExtension = `${EArchiveVolumeExtension}`;

/**
 * Settings of the volumes that a pack or a patch writes.
 *
 * Both configurations hold it flattened, so its fields appear beside their own in JSON and in the generated types.
 */
export type ArchiveVolumeSettings = {
  /**
   * `[header]` written into every volume as chunk 666, or `None` for volumes without one. An `.xrfdb` volume keeps
   * only its entry point ([`Self::list_unstored_header_keys`]).
   */
  header: ArchivePackHeader | null;
  mode: ArchivePackMode;
  /**
   * Maximum size of a volume file in bytes, counting chunk headers, header text, stored payloads and the descriptor
   * table. `None` uses the format's own limit ([`Self::get_volume_cap`]).
   *
   * Packing refuses a cap it cannot keep, while xrCompress treats its size as a target and often exceeds it.
   */
  maxVolumeSize: number | null;
  /**
   * Whether `max_volume_size` may exceed [`Self::VOLUME_SIZE_MAX`], for an engine fork that raised `XRP_MAX_SIZE`. It
   * has no effect on `.xrfdb` volumes.
   */
  isWithOversizedVolumes?: boolean;
  volumeExtension: ArchiveVolumeExtension;
};
