// Auto-generated rust bindings. Do not edit it manually.

import { XrayExtension } from "#/types/xrf-extension";

/**
 * The policy the archive viewers read under, on both sides of IPC: the backend gates its reads by it, and the
 * frontend's bindings carry it as the preview rules.
 *
 * `dds` is the texture the engine loads, which the backend transcodes for display; images are pictures a webview draws
 * as they stand.
 */
export const ARCHIVE_READ_POLICY: ArchiveReadPolicy = {
  audioExtensions: ["ogg", "wav"],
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

/** One volume of a set: where it is, where it mounts, and what it holds, counted at read time. */
export type ArchiveDescriptor = {
  /** Volume file creation time in Unix milliseconds, when the filesystem reports one. */
  createdAt: number | null;
  /** Volume file modification time in Unix milliseconds, when the filesystem reports one. */
  modifiedAt: number | null;
  /** Entries this volume's name table holds, before any merge shadows one of them. */
  entries: number;
  /** How the volume file is laid out, which its extension says. */
  format: ArchiveVolumeFormat;
  /**
   * Root the volume unpacks under: a `.db` volume's `[header] entry_point` with its alias stripped, an `.xrfdb`
   * volume's mount prefix.
   */
  outputRootPath: string;
  /** The volume file this descriptor was read from. */
  path: string;
  /** Bytes this volume's entries occupy as stored, summed while its name table was read. */
  sizeCompressed: number;
  /** Bytes this volume's entries occupy once unpacked, summed while its name table was read. */
  sizeReal: number;
};

/** How an entry's payload is stored in its volume. */
export enum EArchiveEntryCoding {
  /** As the file is. */
  RAW = "raw",
  /** LZO1X, compressed whole: a `.db` entry that shrank. */
  LZO = "lzo",
  /** LZ4 blocks, each decompressed alone: an `.xrfdb` entry that shrank. */
  LZ4 = "lz4",
  /** A coding these tools do not know, by its number in the volume. The entry is listed and refused once it is read. */
  UNKNOWN = "unknown",
}

/** Every `EArchiveEntryCoding` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchiveEntryCoding = `${EArchiveEntryCoding}`;

/** One entry of a volume's name table: where its payload sits and how to verify it. */
export type ArchiveFileDescriptor = {
  /** How the payload is stored. */
  coding: ArchiveEntryCoding;
  /** CRC32 of the unpacked payload, recorded by the packer. */
  crc: number;
  /** Whether the entry names a directory rather than a file with bytes. */
  isDirectory: boolean;
  /**
   * Entry name within its project ([`crate::ArchiveDescriptor::join_entry_name`]): its path below gamedata, or behind
   * `$fs_root$\` when outside it.
   */
  name: string;
  /** Byte offset of the payload inside its volume. */
  offset: number;
  /** Payload bytes as stored in the volume. */
  sizeCompressed: number;
  /** Payload bytes once unpacked. */
  sizeReal: number;
  /** Which volume holds the payload, as a position in [`crate::ArchiveProject::list_archives`]. */
  volume: number;
};

/** What a viewer may read out of a mounted tree, by extension and size, passed to each read it gates. */
export type ArchiveReadPolicy = {
  /** Extensions read as text and decoded from Windows-1251 for display. */
  textExtensions: Array<XrayExtension>;
  /** Ceiling on a text read, which holds the whole entry and its decoded copy in memory. */
  maximumTextSize: number;
  /** Extensions decoded into a picture. Compression does not apply: it is undone before decoding. */
  textureExtensions: Array<XrayExtension>;
  /** Ceiling on a texture entry, which is held whole in memory to decode. */
  maximumTextureSize: number;
  /** Extensions the webview renders itself, so the backend hands the bytes over rather than decoding them. */
  imageExtensions: Array<XrayExtension>;
  /** Ceiling on a picture handed over whole, the same bound a decoded one answers to. */
  maximumImageSize: number;
  /** Extensions played by the webview itself, so the backend only has to hand over the bytes. */
  audioExtensions: Array<XrayExtension>;
  /** Ceiling on an audio entry, which is held whole in memory on the way to the webview. */
  maximumAudioSize: number;
  /** Ceiling on an entry read whole to describe its format. */
  maximumDescribeSize: number;
  /** Ceiling on an entry read whole only to walk the container it is, which buys far less and so admits far less. */
  maximumChunkTreeSize: number;
};

/** One text file read for display: its name, decoded content, and unpacked size. */
export type ArchiveReadResult = {
  /** Name the content was read under. */
  name: string;
  /** Text decoded from Windows-1251, like every engine text format. */
  content: string;
  /** Bytes once unpacked, before decoding. */
  size: number;
};

/** Stored bytes that several file entries of one volume set locate at once. */
export type ArchiveSharedPayload = {
  /** Which volume holds the bytes, as a position in [`crate::ArchiveProject::list_archives`]. */
  volume: number;
  /** Byte offset of the payload inside its volume. */
  offset: number;
  /** Payload bytes as stored in the volume. */
  sizeCompressed: number;
  /** Payload bytes once unpacked. */
  sizeReal: number;
  /** CRC32 of the unpacked payload. */
  crc: number;
  /** Authored names of every file entry located here, in name order; always two or more. */
  names: Array<string>;
};

/** How a volume file is laid out, which its extension says. */
export enum EArchiveVolumeFormat {
  /** The engine's own chunked volume, `.db*` and `.xdb*`. */
  DB = "db",
  /** The volume only these tools and the native game read, `.xrfdb*`: LZ4 blocks that decompress alone. */
  XRFDB = "xrfdb",
}

/** Every `EArchiveVolumeFormat` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ArchiveVolumeFormat = `${EArchiveVolumeFormat}`;
