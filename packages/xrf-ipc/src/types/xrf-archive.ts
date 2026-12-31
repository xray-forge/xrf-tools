// Auto-generated rust bindings. Do not edit it manually.

import { XrayExtension } from "#/types/xrf-extension";

/**
 * Policy of the archive viewers, checked by the backend and exported to the frontend's bindings as the preview rules.
 *
 * The backend converts `dds` textures for display, while images are drawn by the webview as they are.
 */
export const ARCHIVE_READ_POLICY: ArchiveReadPolicy = {
  audioExtensions: ["flac", "ogg", "wav"],
  imageExtensions: ["bmp", "jpeg", "jpg", "png"],
  maximumAudioSize: 67108864,
  maximumChunkTreeSize: 8388608,
  maximumDescribeSize: 67108864,
  maximumImageSize: 33554432,
  maximumTextSize: 10485760,
  maximumTextureSize: 33554432,
  textExtensions: [
    "bat",
    "cmd",
    "cs",
    "ds",
    "gs",
    "h",
    "hlsl",
    "hs",
    "ini",
    "json",
    "log",
    "ltx",
    "lua",
    "md",
    "ps",
    "py",
    "s",
    "script",
    "seq",
    "txt",
    "vs",
    "xml",
  ],
  textureExtensions: ["dds"],
};

/** One volume of a set: its file, mount prefix and totals. */
export type ArchiveDescriptor = {
  /** Volume file creation time in Unix milliseconds, when the filesystem reports one. */
  createdAt: number | null;
  /** Volume file modification time in Unix milliseconds, when the filesystem reports one. */
  modifiedAt: number | null;
  /** Rows in the volume's own name table, before merging. */
  entries: number;
  /** Layout of the volume file, taken from its extension. */
  format: ArchiveVolumeFormat;
  /**
   * Directory the volume unpacks under: the `[header] entry_point` of a `.db` volume without its alias, or the mount
   * prefix of an `.xrfdb` one.
   */
  outputRootPath: string;
  /** Path of the volume file. */
  path: string;
  /** Stored bytes of the volume's entries, before merging. */
  sizeCompressed: number;
  /** Unpacked bytes of the volume's entries, before merging. */
  sizeReal: number;
};

/** Storage of an entry's payload in its volume. */
export enum EArchiveEntryCoding {
  /** Uncompressed bytes. */
  RAW = "raw",
  /** LZO1X of the whole payload, in a `.db` volume. */
  LZO = "lzo",
  /** LZ4 blocks, each decompressed on its own, in an `.xrfdb` volume. */
  LZ4 = "lz4",
  /** Unknown coding, by its number in the volume. The entry is listed, and reading it fails. */
  UNKNOWN = "unknown",
}

/** Every `EArchiveEntryCoding` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchiveEntryCoding = `${EArchiveEntryCoding}`;

/** Entry of a volume's name table, a file or a directory. */
export type ArchiveFileDescriptor = {
  /** Storage of the payload. */
  coding: ArchiveEntryCoding;
  /** CRC32 of the unpacked payload. */
  crc: number;
  /** Whether the entry names a directory rather than a file. */
  isDirectory: boolean;
  /**
   * Name in the project ([`crate::ArchiveDescriptor::join_entry_name`]): the path below gamedata, or the registered
   * path behind `$fs_root$\` outside it.
   */
  name: string;
  /** Offset of the payload in its volume, in bytes. */
  offset: number;
  /** Stored size in bytes. */
  sizeCompressed: number;
  /** Unpacked size in bytes. */
  sizeReal: number;
  /** Position of the volume in [`crate::ArchiveProject::list_archives`]. */
  volume: number;
};

/** Extensions and size limits, in bytes, for what a viewer may read from a mounted tree. */
export type ArchiveReadPolicy = {
  /** Extensions shown as text, decoded from Windows-1251. */
  textExtensions: Array<XrayExtension>;
  /** Largest text file; the entry and its decoded copy are both held in memory. */
  maximumTextSize: number;
  /** Extensions decoded into a picture before display. */
  textureExtensions: Array<XrayExtension>;
  /** Largest texture entry, held whole in memory to decode. */
  maximumTextureSize: number;
  /** Extensions the webview renders itself from the raw bytes. */
  imageExtensions: Array<XrayExtension>;
  /** Largest image entry. */
  maximumImageSize: number;
  /** Extensions the webview plays itself from the raw bytes. */
  audioExtensions: Array<XrayExtension>;
  /** Largest audio entry, held whole in memory. */
  maximumAudioSize: number;
  /** Largest entry read whole to describe its format. */
  maximumDescribeSize: number;
  /** Largest entry read whole only to list its chunk tree. */
  maximumChunkTreeSize: number;
};

/** Text file read for display. */
export type ArchiveReadResult = {
  /** Name the file was read by. */
  name: string;
  /** Text decoded from Windows-1251. */
  content: string;
  /** Unpacked size in bytes, before decoding. */
  size: number;
};

/** Payload shared by several file entries of one volume set. */
export type ArchiveSharedPayload = {
  /** Position of the volume in [`crate::ArchiveProject::list_archives`]. */
  volume: number;
  /** Offset of the payload in its volume, in bytes. */
  offset: number;
  /** Stored size in bytes. */
  sizeCompressed: number;
  /** Unpacked size in bytes. */
  sizeReal: number;
  /** CRC32 of the unpacked payload. */
  crc: number;
  /** Project names of the file entries sharing the payload, sorted; always two or more. */
  names: Array<string>;
};

/** Layout of a volume file, taken from its extension. */
export enum EArchiveVolumeFormat {
  /** Chunked volume of the engine, `.db*` and `.xdb*`. */
  DB = "db",
  /** Volume of LZ4 blocks, `.xrfdb*`, read only by these tools and the native game. */
  XRFDB = "xrfdb",
}

/** Every `EArchiveVolumeFormat` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchiveVolumeFormat = `${EArchiveVolumeFormat}`;
