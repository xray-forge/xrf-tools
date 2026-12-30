// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { GameSpawnRequest, SpawnListedLevel } from "#/types/xray-spawn-builder";
import { SessionRestore } from "#/types/xrf-editor-core";
import {
  ESpawnChunkKind,
  SpawnBuildResult,
  SpawnChunk,
  SpawnConversionResult,
  SpawnConvertRequest,
  SpawnSessionDescriptor,
} from "#/types/xrf-editor-xray-spawn";
import { JobProgress } from "#/types/xrf-job";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";

/** The wire name of every command of the `xray-spawn` plugin. */
export enum EXraySpawnCommand {
  BUILD_SPAWN = "plugin:xray-spawn|build_spawn",
  CLOSE_FILE = "plugin:xray-spawn|close_file",
  LIST_LEVELS = "plugin:xray-spawn|list_levels",
  OPEN_FILE = "plugin:xray-spawn|open_file",
  PACK_FILE = "plugin:xray-spawn|pack_file",
  READ_CHUNK = "plugin:xray-spawn|read_chunk",
  RESTORE_FILE = "plugin:xray-spawn|restore_file",
  SAVE_FILE = "plugin:xray-spawn|save_file",
  SAVE_UNPACKED_DIRECTORY = "plugin:xray-spawn|save_unpacked_directory",
  UNPACK_FILE = "plugin:xray-spawn|unpack_file",
}

/** Commands */
export const xraySpawnCommands = {
  /**
   * Builds a game spawn from a game's levels as a job and publishes it, as a commit when mounted.
   *
   * The job can be cancelled until it writes. `is_dltx` reads the game's configs with the DLTX patch dialect.
   */
  buildSpawn: (request: GameSpawnRequest, isDltx: boolean, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<SpawnBuildResult>(EXraySpawnCommand.BUILD_SPAWN, { request, isDltx, jobId, progress }),
  /** Closes the spawns of `session_ids`, opened or still opening. */
  closeFile: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EXraySpawnCommand.CLOSE_FILE, { sessionIds }),
  /**
   * Lists the levels of `configs/game_levels.ltx` under `gamedata`, in its order, each marked by whether its directory
   * under `levels_root` holds `level.ai`, `level.spawn` and `level.game`.
   */
  listLevels: (gamedata: string, levelsRoot: string) =>
    __TAURI_INVOKE<Array<SpawnListedLevel>>(EXraySpawnCommand.LIST_LEVELS, { gamedata, levelsRoot }),
  /** Opens the packed spawn at `path` and returns its description without the large chunks. */
  openFile: (sessionId: SessionId, path: string) =>
    __TAURI_INVOKE<SessionSnapshot<SpawnSessionDescriptor>>(EXraySpawnCommand.OPEN_FILE, { sessionId, path }),
  /**
   * Packs a directory of spawn chunks into one file as a job, on the lane shared with unpacking. Refuses an existing
   * file unless forced.
   */
  packFile: (request: SpawnConvertRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<SpawnConversionResult>(EXraySpawnCommand.PACK_FILE, { request, jobId, progress }),
  /** Returns a copy of one large chunk of the spawn `session_id` holds. */
  readChunk: (sessionId: SessionId, chunk: ESpawnChunkKind) =>
    __TAURI_INVOKE<SessionSnapshot<SpawnChunk>>(EXraySpawnCommand.READ_CHUNK, { sessionId, chunk }),
  /** Returns the newest spawn `tool` opened in the calling window, described without its large chunks. */
  restoreFile: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SpawnSessionDescriptor>>(EXraySpawnCommand.RESTORE_FILE, { tool }),
  /**
   * Writes the spawn `session_id` holds to `path` as a packed file, published atomically and as a commit when mounted.
   * Refuses an existing `path`, in any case, unless `is_forced`.
   */
  saveFile: (path: string, sessionId: SessionId, isForced: boolean) =>
    __TAURI_INVOKE<null>(EXraySpawnCommand.SAVE_FILE, { path, sessionId, isForced }),
  /**
   * Writes the spawn `session_id` holds into directory `path` as unpacked chunks, published together and as one commit
   * when mounted. Refuses an existing `path`, in any case, unless `is_forced`.
   */
  saveUnpackedDirectory: (path: string, sessionId: SessionId, isForced: boolean) =>
    __TAURI_INVOKE<null>(EXraySpawnCommand.SAVE_UNPACKED_DIRECTORY, { path, sessionId, isForced }),
  /**
   * Unpacks a spawn file into a directory of chunks as a job, on the lane shared with packing. Refuses an existing
   * directory unless forced.
   */
  unpackFile: (request: SpawnConvertRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<SpawnConversionResult>(EXraySpawnCommand.UNPACK_FILE, { request, jobId, progress }),
};

/** What each command of the `xray-spawn` plugin takes and resolves to, keyed by its wire name. */
export interface IXraySpawnCommandSignatures {
  [EXraySpawnCommand.BUILD_SPAWN]: IIpcCommandSignature<
    typeof xraySpawnCommands.buildSpawn,
    ["request", "isDltx", "jobId", "progress"]
  >;
  [EXraySpawnCommand.CLOSE_FILE]: IIpcCommandSignature<typeof xraySpawnCommands.closeFile, ["sessionIds"]>;
  [EXraySpawnCommand.LIST_LEVELS]: IIpcCommandSignature<
    typeof xraySpawnCommands.listLevels,
    ["gamedata", "levelsRoot"]
  >;
  [EXraySpawnCommand.OPEN_FILE]: IIpcCommandSignature<typeof xraySpawnCommands.openFile, ["sessionId", "path"]>;
  [EXraySpawnCommand.PACK_FILE]: IIpcCommandSignature<
    typeof xraySpawnCommands.packFile,
    ["request", "jobId", "progress"]
  >;
  [EXraySpawnCommand.READ_CHUNK]: IIpcCommandSignature<typeof xraySpawnCommands.readChunk, ["sessionId", "chunk"]>;
  [EXraySpawnCommand.RESTORE_FILE]: IIpcCommandSignature<typeof xraySpawnCommands.restoreFile, ["tool"]>;
  [EXraySpawnCommand.SAVE_FILE]: IIpcCommandSignature<
    typeof xraySpawnCommands.saveFile,
    ["path", "sessionId", "isForced"]
  >;
  [EXraySpawnCommand.SAVE_UNPACKED_DIRECTORY]: IIpcCommandSignature<
    typeof xraySpawnCommands.saveUnpackedDirectory,
    ["path", "sessionId", "isForced"]
  >;
  [EXraySpawnCommand.UNPACK_FILE]: IIpcCommandSignature<
    typeof xraySpawnCommands.unpackFile,
    ["request", "jobId", "progress"]
  >;
}
