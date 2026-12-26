// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { ArchiveReadResult, ArchiveSharedPayload } from "#/types/xrf-archive";
import {
  ArchiveExtractDirectoryResult,
  ArchiveExtractResult,
  ArchivePackConfig,
  ArchivePackResult,
  ArchivePatchConfig,
  ArchivePatchResult,
  ArchiveUnpackResult,
  ArchiveVolumeSettings,
} from "#/types/xrf-archive-pack";
import { ArchiveStatistics } from "#/types/xrf-archive-stats";
import { AudioTransportId } from "#/types/xrf-audio";
import {
  ArchiveFileDescription,
  ArchiveOverrideReport,
  ArchiveResolution,
  ArchivesExtractRequest,
  ArchivesPackRequest,
  ArchivesPatchRequest,
  ArchiveSubject,
  ArchivesUnpackRequest,
  AudioDescriptor,
  ImageDescriptor,
} from "#/types/xrf-editor-archives";
import { AssetTextureDescriptor, SessionRestore } from "#/types/xrf-editor-core";
import { JobProgress } from "#/types/xrf-job";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `archives` plugin. */
export enum EArchivesCommand {
  CLOSE_SUBJECT = "plugin:archives|close_subject",
  DESCRIBE_RESOLUTION = "plugin:archives|describe_resolution",
  DESCRIBE_STATISTICS = "plugin:archives|describe_statistics",
  EXTRACT_DIRECTORY = "plugin:archives|extract_directory",
  EXTRACT_FILE = "plugin:archives|extract_file",
  LIST_OVERRIDES = "plugin:archives|list_overrides",
  LIST_SHARED_PAYLOADS = "plugin:archives|list_shared_payloads",
  OPEN_VOLUMES = "plugin:archives|open_volumes",
  OPEN_WORLD = "plugin:archives|open_world",
  READ_FILE = "plugin:archives|read_file",
  RESTORE_SUBJECT = "plugin:archives|restore_subject",
  DESCRIBE_FILE = "plugin:archives|describe_file",
  DESCRIBE_AUDIO = "plugin:archives|describe_audio",
  DESCRIBE_TEXTURE = "plugin:archives|describe_texture",
  DESCRIBE_IMAGE = "plugin:archives|describe_image",
  OPEN_AUDIO_PREVIEW = "plugin:archives|open_audio_preview",
  DEFAULT_PACK_CONFIG = "plugin:archives|default_pack_config",
  EXPORT_PACK_CONFIG = "plugin:archives|export_pack_config",
  IMPORT_PACK_CONFIG = "plugin:archives|import_pack_config",
  LIST_PACK_VOLUMES = "plugin:archives|list_pack_volumes",
  LIST_UNSTORED_HEADER_KEYS = "plugin:archives|list_unstored_header_keys",
  PACK_DIRECTORY = "plugin:archives|pack_directory",
  COMPARE_ARCHIVES = "plugin:archives|compare_archives",
  DEFAULT_PATCH_CONFIG = "plugin:archives|default_patch_config",
  EXPORT_PATCH_CONFIG = "plugin:archives|export_patch_config",
  IMPORT_PATCH_CONFIG = "plugin:archives|import_patch_config",
  LIST_PATCH_VOLUMES = "plugin:archives|list_patch_volumes",
  PATCH_ARCHIVES = "plugin:archives|patch_archives",
  UNPACK_DIRECTORY = "plugin:archives|unpack_directory",
}

/** Commands */
export const archivesCommands = {
  /** Closes the subjects of `session_ids`, opened or still opening. */
  closeSubject: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EArchivesCommand.CLOSE_SUBJECT, { sessionIds }),
  /** Lists the sources the open subject searches for an engine path, in search order. */
  describeResolution: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveResolution>>(EArchivesCommand.DESCRIBE_RESOLUTION, { sessionId }),
  /** Breaks down the open subject by extension, directory, size and source. */
  describeStatistics: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveStatistics>>(EArchivesCommand.DESCRIBE_STATISTICS, { sessionId }),
  /**
   * Extracts every file under one directory of the open subject as a job. Refuses to overwrite existing files unless
   * forced, before it writes anything.
   */
  extractDirectory: (request: ArchivesExtractRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<ArchiveExtractDirectoryResult>(EArchivesCommand.EXTRACT_DIRECTORY, { request, jobId, progress }),
  /** Writes one file of the open subject to a path the user chose. */
  extractFile: (sessionId: SessionId, name: string, destination: string) =>
    __TAURI_INVOKE<ArchiveExtractResult>(EArchivesCommand.EXTRACT_FILE, { sessionId, name, destination }),
  /** Lists the engine paths the open subject holds in several copies, and the copies no lookup reaches. */
  listOverrides: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveOverrideReport>>(EArchivesCommand.LIST_OVERRIDES, { sessionId }),
  /** Lists the payloads that several entries of the open volume set share. */
  listSharedPayloads: (sessionId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<Array<ArchiveSharedPayload>>>(EArchivesCommand.LIST_SHARED_PAYLOADS, { sessionId }),
  /** Opens one archive volume, or every volume under a directory, as a single name table. */
  openVolumes: (sessionId: SessionId, path: string) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveSubject>>(EArchivesCommand.OPEN_VOLUMES, { sessionId, path }),
  /**
   * Opens a game directory as the engine mounts it, with its archives and the loose files that override them.
   *
   * A commit that changes what the listing read lists the world again, at a new revision.
   */
  openWorld: (sessionId: SessionId, roots: XrayRoots) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveSubject>>(EArchivesCommand.OPEN_WORLD, { sessionId, roots }),
  /** Reads one file of the open subject as text, within the size limit of the viewer's read policy. */
  readFile: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveReadResult>>(EArchivesCommand.READ_FILE, { sessionId, name }),
  /** Returns the newest subject `tool` opened in the calling window, so a reloaded page can attach to it. */
  restoreSubject: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<ArchiveSubject>>(EArchivesCommand.RESTORE_SUBJECT, { tool }),
  /**
   * Describes one entry of the open subject as text, for a format the viewer cannot draw.
   *
   * It runs on the pool, because a describer may parse a whole level bundle or seek through a large file.
   */
  describeFile: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<ArchiveFileDescription>>(EArchivesCommand.DESCRIBE_FILE, { sessionId, name }),
  /** Describes a sound of the open subject by its stream header and X-Ray parameters. */
  describeAudio: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<AudioDescriptor>>(EArchivesCommand.DESCRIBE_AUDIO, { sessionId, name }),
  /** Describes a texture of the open subject without decoding it into a picture. */
  describeTexture: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<AssetTextureDescriptor>>(EArchivesCommand.DESCRIBE_TEXTURE, { sessionId, name }),
  /**
   * Describes a picture of the open subject that the webview draws from its stored bytes.
   *
   * # Errors
   *
   * Returns an error when the subject has no such file, its bytes cannot be read, or the webview does not draw its
   * extension.
   */
  describeImage: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<SessionSnapshot<ImageDescriptor>>(EArchivesCommand.DESCRIBE_IMAGE, { sessionId, name }),
  /**
   * Opens a sound of the open subject as a preview, stopped at its start, that the calling window plays through the
   * application's audio.
   */
  openAudioPreview: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<AudioTransportId>(EArchivesCommand.OPEN_AUDIO_PREVIEW, { sessionId, name }),
  /** Returns the default packing configuration, with nothing chosen yet. */
  defaultPackConfig: () => __TAURI_INVOKE<ArchivePackConfig>(EArchivesCommand.DEFAULT_PACK_CONFIG),
  /** Writes the selection rules of a configuration to a packing configuration file. */
  exportPackConfig: (path: string, config: ArchivePackConfig) =>
    __TAURI_INVOKE<null>(EArchivesCommand.EXPORT_PACK_CONFIG, { path, config }),
  /** Reads a packing configuration file over the caller's configuration. */
  importPackConfig: (path: string, config: ArchivePackConfig) =>
    __TAURI_INVOKE<ArchivePackConfig>(EArchivesCommand.IMPORT_PACK_CONFIG, { path, config }),
  /** Lists the volumes of this configuration's set that the destination already holds. */
  listPackVolumes: (config: ArchivePackConfig) =>
    __TAURI_INVOKE<Array<string>>(EArchivesCommand.LIST_PACK_VOLUMES, { config }),
  /**
   * Lists the header keys that a set written with these settings does not store, which a pack or patch confirmation
   * names. An `.xrfdb` volume stores only its mount path.
   */
  listUnstoredHeaderKeys: (settings: ArchiveVolumeSettings) =>
    __TAURI_INVOKE<Array<string>>(EArchivesCommand.LIST_UNSTORED_HEADER_KEYS, { settings }),
  /** Packs a directory using the supplied configuration. */
  packDirectory: (request: ArchivesPackRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<ArchivePackResult>(EArchivesCommand.PACK_DIRECTORY, { request, jobId, progress }),
  /** Compares two roots without writing files. */
  compareArchives: (request: ArchivesPatchRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<ArchivePatchResult>(EArchivesCommand.COMPARE_ARCHIVES, { request, jobId, progress }),
  /** Returns the format defaults with empty paths and the volume name `patch`. */
  defaultPatchConfig: () => __TAURI_INVOKE<ArchivePatchConfig>(EArchivesCommand.DEFAULT_PATCH_CONFIG),
  /** Writes the comparison scope and header of a configuration to a patching configuration file. */
  exportPatchConfig: (path: string, config: ArchivePatchConfig) =>
    __TAURI_INVOKE<null>(EArchivesCommand.EXPORT_PATCH_CONFIG, { path, config }),
  /** Reads a patching configuration file over the caller's configuration. */
  importPatchConfig: (path: string, config: ArchivePatchConfig) =>
    __TAURI_INVOKE<ArchivePatchConfig>(EArchivesCommand.IMPORT_PATCH_CONFIG, { path, config }),
  /** Lists the volumes of this configuration's set that the output already holds. */
  listPatchVolumes: (config: ArchivePatchConfig) =>
    __TAURI_INVOKE<Array<string>>(EArchivesCommand.LIST_PATCH_VOLUMES, { config }),
  /** Publishes added and modified entries as patch volumes. */
  patchArchives: (request: ArchivesPatchRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<ArchivePatchResult>(EArchivesCommand.PATCH_ARCHIVES, { request, jobId, progress }),
  /**
   * Unpacks every archive of a directory into a destination tree as a cancellable job. Refuses to overwrite existing
   * files unless forced, before it writes anything.
   */
  unpackDirectory: (request: ArchivesUnpackRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<ArchiveUnpackResult>(EArchivesCommand.UNPACK_DIRECTORY, { request, jobId, progress }),
};

/** What each command of the `archives` plugin takes and resolves to, keyed by its wire name. */
export interface IArchivesCommandSignatures {
  [EArchivesCommand.CLOSE_SUBJECT]: IIpcCommandSignature<typeof archivesCommands.closeSubject, ["sessionIds"]>;
  [EArchivesCommand.DESCRIBE_RESOLUTION]: IIpcCommandSignature<
    typeof archivesCommands.describeResolution,
    ["sessionId"]
  >;
  [EArchivesCommand.DESCRIBE_STATISTICS]: IIpcCommandSignature<
    typeof archivesCommands.describeStatistics,
    ["sessionId"]
  >;
  [EArchivesCommand.EXTRACT_DIRECTORY]: IIpcCommandSignature<
    typeof archivesCommands.extractDirectory,
    ["request", "jobId", "progress"]
  >;
  [EArchivesCommand.EXTRACT_FILE]: IIpcCommandSignature<
    typeof archivesCommands.extractFile,
    ["sessionId", "name", "destination"]
  >;
  [EArchivesCommand.LIST_OVERRIDES]: IIpcCommandSignature<typeof archivesCommands.listOverrides, ["sessionId"]>;
  [EArchivesCommand.LIST_SHARED_PAYLOADS]: IIpcCommandSignature<
    typeof archivesCommands.listSharedPayloads,
    ["sessionId"]
  >;
  [EArchivesCommand.OPEN_VOLUMES]: IIpcCommandSignature<typeof archivesCommands.openVolumes, ["sessionId", "path"]>;
  [EArchivesCommand.OPEN_WORLD]: IIpcCommandSignature<typeof archivesCommands.openWorld, ["sessionId", "roots"]>;
  [EArchivesCommand.READ_FILE]: IIpcCommandSignature<typeof archivesCommands.readFile, ["sessionId", "name"]>;
  [EArchivesCommand.RESTORE_SUBJECT]: IIpcCommandSignature<typeof archivesCommands.restoreSubject, ["tool"]>;
  [EArchivesCommand.DESCRIBE_FILE]: IIpcCommandSignature<typeof archivesCommands.describeFile, ["sessionId", "name"]>;
  [EArchivesCommand.DESCRIBE_AUDIO]: IIpcCommandSignature<typeof archivesCommands.describeAudio, ["sessionId", "name"]>;
  [EArchivesCommand.DESCRIBE_TEXTURE]: IIpcCommandSignature<
    typeof archivesCommands.describeTexture,
    ["sessionId", "name"]
  >;
  [EArchivesCommand.DESCRIBE_IMAGE]: IIpcCommandSignature<typeof archivesCommands.describeImage, ["sessionId", "name"]>;
  [EArchivesCommand.OPEN_AUDIO_PREVIEW]: IIpcCommandSignature<
    typeof archivesCommands.openAudioPreview,
    ["sessionId", "name"]
  >;
  [EArchivesCommand.DEFAULT_PACK_CONFIG]: IIpcCommandSignature<typeof archivesCommands.defaultPackConfig, []>;
  [EArchivesCommand.EXPORT_PACK_CONFIG]: IIpcCommandSignature<
    typeof archivesCommands.exportPackConfig,
    ["path", "config"]
  >;
  [EArchivesCommand.IMPORT_PACK_CONFIG]: IIpcCommandSignature<
    typeof archivesCommands.importPackConfig,
    ["path", "config"]
  >;
  [EArchivesCommand.LIST_PACK_VOLUMES]: IIpcCommandSignature<typeof archivesCommands.listPackVolumes, ["config"]>;
  [EArchivesCommand.LIST_UNSTORED_HEADER_KEYS]: IIpcCommandSignature<
    typeof archivesCommands.listUnstoredHeaderKeys,
    ["settings"]
  >;
  [EArchivesCommand.PACK_DIRECTORY]: IIpcCommandSignature<
    typeof archivesCommands.packDirectory,
    ["request", "jobId", "progress"]
  >;
  [EArchivesCommand.COMPARE_ARCHIVES]: IIpcCommandSignature<
    typeof archivesCommands.compareArchives,
    ["request", "jobId", "progress"]
  >;
  [EArchivesCommand.DEFAULT_PATCH_CONFIG]: IIpcCommandSignature<typeof archivesCommands.defaultPatchConfig, []>;
  [EArchivesCommand.EXPORT_PATCH_CONFIG]: IIpcCommandSignature<
    typeof archivesCommands.exportPatchConfig,
    ["path", "config"]
  >;
  [EArchivesCommand.IMPORT_PATCH_CONFIG]: IIpcCommandSignature<
    typeof archivesCommands.importPatchConfig,
    ["path", "config"]
  >;
  [EArchivesCommand.LIST_PATCH_VOLUMES]: IIpcCommandSignature<typeof archivesCommands.listPatchVolumes, ["config"]>;
  [EArchivesCommand.PATCH_ARCHIVES]: IIpcCommandSignature<
    typeof archivesCommands.patchArchives,
    ["request", "jobId", "progress"]
  >;
  [EArchivesCommand.UNPACK_DIRECTORY]: IIpcCommandSignature<
    typeof archivesCommands.unpackDirectory,
    ["request", "jobId", "progress"]
  >;
}
