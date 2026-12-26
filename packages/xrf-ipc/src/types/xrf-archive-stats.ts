// Auto-generated rust bindings. Do not edit it manually.

/** Compression totals of a volume set. */
export type ArchiveCompression = {
  /** Bytes the payloads occupy as stored. */
  sizeCompressed: number;
  /** Bytes they occupy once unpacked. */
  sizeReal: number;
  /** Entries whose stored size equals their unpacked size, which marks an uncompressed payload. */
  storedUncompressed: number;
};

/** Files under one top-level directory. */
export type ArchiveDirectoryUsage = {
  /** First path segment, or `None` for files at the root. */
  directory: string | null;
  measure: ArchiveMeasure;
  /** Stored bytes, or `None` when any of the files records none, as in a mounted world. */
  sizeCompressed: number | null;
};

/** Files sharing one extension. */
export type ArchiveExtensionUsage = {
  /** Extension as spelled, case kept, or `None` for names without one. */
  extension: string | null;
  /** Whether [`xrf_extension::XrayExtension`] knows this extension. */
  isDeclared: boolean;
  measure: ArchiveMeasure;
  /** Stored bytes, or `None` when any of the files records none, as in a mounted world. */
  sizeCompressed: number | null;
};

/** One of the largest files. */
export type ArchiveLargestEntry = {
  /** Engine path of the file. */
  name: string;
  /** Unpacked bytes. */
  sizeReal: number;
  /** Stored bytes, or `None` for a mounted world. */
  sizeCompressed: number | null;
};

/** Number of files and their unpacked size. */
export type ArchiveMeasure = {
  /** Files counted, directories excluded. */
  files: number;
  /** Unpacked bytes of those files. */
  sizeReal: number;
};

/** Sources the files come from, and the copies the search order hides. */
export type ArchiveOrigins = {
  /** Winning files that are loose on disk. */
  loose: ArchiveMeasure;
  /** Winning files inside volumes. */
  archived: ArchiveMeasure;
  /** Hidden copies across every source. */
  hidden: ArchiveMeasure;
  /** One row per source in search priority order, followed by any source the caller did not list, by name. */
  sources: Array<ArchiveSourceUsage>;
};

/** Totals over every file. */
export type ArchiveOverview = {
  /** Files and their unpacked bytes; the extension, directory and size rows each sum to it. */
  total: ArchiveMeasure;
  /** Number of volumes for a volume set, or mounts for a world. */
  sources: number;
  /** Entries naming a directory rather than a file. */
  directories: number;
  /** Files of zero length. */
  emptyFiles: number;
  /** Unpacked bytes of the largest single file. */
  largestFile: number;
  /** Mean unpacked bytes per file, zero when there are none. */
  meanFile: number;
  /** Median unpacked bytes per file, zero when there are none. */
  medianFile: number;
};

/** Files whose unpacked size falls in one band. */
export type ArchiveSizeBand = {
  /** Smallest size in the band, inclusive. */
  from: number;
  /** Exclusive upper bound, or `None` for the open-ended top band. */
  to: number | null;
  measure: ArchiveMeasure;
};

/** Winning and hidden copies of one source. */
export type ArchiveSourceUsage = {
  /** Path of the volume file or loose root; a mount of several volumes gives one row per volume. */
  source: string;
  /** Whether the counted copies are loose files; false when nothing was counted. */
  isLoose: boolean;
  /** Copies in this source that win. */
  wins: ArchiveMeasure;
  /** Copies in this source hidden by a higher-priority source. */
  hides: ArchiveMeasure;
};

/** Breakdown of a volume set or a mounted world. */
export type ArchiveStatistics = {
  overview: ArchiveOverview;
  /** One row per extension, largest unpacked total first. */
  extensions: Array<ArchiveExtensionUsage>;
  /** One row per top-level directory, largest unpacked total first. */
  directories: Array<ArchiveDirectoryUsage>;
  /** Non-empty size bands, ascending. */
  sizes: Array<ArchiveSizeBand>;
  /** Up to twenty largest files, largest first, equal sizes by name. */
  largest: Array<ArchiveLargestEntry>;
  /** Compression totals, or `None` unless every file has a stored size; always `None` for a world. */
  compression: ArchiveCompression | null;
  /** One row per volume in merge order, or `None` for a world. */
  volumes: Array<ArchiveVolumeSummary> | null;
  /** Sources the files come from, and the copies the search order hides. */
  origins: ArchiveOrigins;
};

/** One volume of a set, before merging. */
export type ArchiveVolumeSummary = {
  /** Path of the volume file. */
  path: string;
  /** Entries in the volume's name table, directories included. */
  entries: number;
  /** Stored bytes of the entries. */
  sizeCompressed: number;
  /** Unpacked bytes of the entries. */
  sizeReal: number;
  /** Volume file modification time in Unix milliseconds, when the filesystem reports one. */
  modifiedAt: number | null;
};
