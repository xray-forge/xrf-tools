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
} from "#/types/xrf-editor-spawn";
import { JobProgress } from "#/types/xrf-job";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";

/** The wire name of every command of the `spawn` plugin. */
export enum ESpawnCommand {
  BUILD_SPAWN = "plugin:spawn|build_spawn",
  CLOSE_FILE = "plugin:spawn|close_file",
  LIST_LEVELS = "plugin:spawn|list_levels",
  OPEN_FILE = "plugin:spawn|open_file",
  PACK_FILE = "plugin:spawn|pack_file",
  READ_CHUNK = "plugin:spawn|read_chunk",
  RESTORE_FILE = "plugin:spawn|restore_file",
  SAVE_FILE = "plugin:spawn|save_file",
  SAVE_UNPACKED_DIRECTORY = "plugin:spawn|save_unpacked_directory",
  UNPACK_FILE = "plugin:spawn|unpack_file",
}

/** Commands */
export const spawnCommands = {
  /**
   * Builds a game spawn from a game's levels as a job and publishes it, as a commit when mounted.
   *
   * The job can be cancelled until it writes. `is_dltx` reads the game's configs with the DLTX patch dialect.
   */
  buildSpawn: (request: GameSpawnRequest, isDltx: boolean, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<SpawnBuildResult>(ESpawnCommand.BUILD_SPAWN, { request, isDltx, jobId, progress }),
  /** Closes the spawns of `session_ids`, opened or still opening. */
  closeFile: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(ESpawnCommand.CLOSE_FILE, { sessionIds }),
  /**
   * Lists the levels of `configs/game_levels.ltx` under `gamedata`, in its order, each marked by whether its directory
   * under `levels_root` holds `level.ai`, `level.spawn` and `level.game`.
   */
  listLevels: (gamedata: string, levelsRoot: string) =>
    __TAURI_INVOKE<Array<SpawnListedLevel>>(ESpawnCommand.LIST_LEVELS, { gamedata, levelsRoot }),
  /** Opens the packed spawn at `path` and returns its description without the large chunks. */
  openFile: (sessionId: SessionId, path: string) =>
    __TAURI_INVOKE<SessionSnapshot<SpawnSessionDescriptor>>(ESpawnCommand.OPEN_FILE, { sessionId, path }),
  /**
   * Packs a directory of spawn chunks into one file as a job, on the lane shared with unpacking. Refuses an existing
   * file unless forced.
   */
  packFile: (request: SpawnConvertRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<SpawnConversionResult>(ESpawnCommand.PACK_FILE, { request, jobId, progress }),
  /** Returns a copy of one large chunk of the spawn `session_id` holds. */
  readChunk: (sessionId: SessionId, chunk: ESpawnChunkKind) =>
    __TAURI_INVOKE<SessionSnapshot<SpawnChunk>>(ESpawnCommand.READ_CHUNK, { sessionId, chunk }),
  /** Returns the newest spawn `tool` opened in the calling window, described without its large chunks. */
  restoreFile: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<SpawnSessionDescriptor>>(ESpawnCommand.RESTORE_FILE, { tool }),
  /**
   * Writes the spawn `session_id` holds to `path` as a packed file, published atomically and as a commit when mounted.
   * Refuses an existing `path`, in any case, unless `is_forced`.
   */
  saveFile: (path: string, sessionId: SessionId, isForced: boolean) =>
    __TAURI_INVOKE<null>(ESpawnCommand.SAVE_FILE, { path, sessionId, isForced }),
  /**
   * Writes the spawn `session_id` holds into directory `path` as unpacked chunks, published together and as one commit
   * when mounted. Refuses an existing `path`, in any case, unless `is_forced`.
   */
  saveUnpackedDirectory: (path: string, sessionId: SessionId, isForced: boolean) =>
    __TAURI_INVOKE<null>(ESpawnCommand.SAVE_UNPACKED_DIRECTORY, { path, sessionId, isForced }),
  /**
   * Unpacks a spawn file into a directory of chunks as a job, on the lane shared with packing. Refuses an existing
   * directory unless forced.
   */
  unpackFile: (request: SpawnConvertRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<SpawnConversionResult>(ESpawnCommand.UNPACK_FILE, { request, jobId, progress }),
};

/** What each command of the `spawn` plugin takes and resolves to, keyed by its wire name. */
export interface ISpawnCommandSignatures {
  [ESpawnCommand.BUILD_SPAWN]: IIpcCommandSignature<
    typeof spawnCommands.buildSpawn,
    ["request", "isDltx", "jobId", "progress"]
  >;
  [ESpawnCommand.CLOSE_FILE]: IIpcCommandSignature<typeof spawnCommands.closeFile, ["sessionIds"]>;
  [ESpawnCommand.LIST_LEVELS]: IIpcCommandSignature<typeof spawnCommands.listLevels, ["gamedata", "levelsRoot"]>;
  [ESpawnCommand.OPEN_FILE]: IIpcCommandSignature<typeof spawnCommands.openFile, ["sessionId", "path"]>;
  [ESpawnCommand.PACK_FILE]: IIpcCommandSignature<typeof spawnCommands.packFile, ["request", "jobId", "progress"]>;
  [ESpawnCommand.READ_CHUNK]: IIpcCommandSignature<typeof spawnCommands.readChunk, ["sessionId", "chunk"]>;
  [ESpawnCommand.RESTORE_FILE]: IIpcCommandSignature<typeof spawnCommands.restoreFile, ["tool"]>;
  [ESpawnCommand.SAVE_FILE]: IIpcCommandSignature<typeof spawnCommands.saveFile, ["path", "sessionId", "isForced"]>;
  [ESpawnCommand.SAVE_UNPACKED_DIRECTORY]: IIpcCommandSignature<
    typeof spawnCommands.saveUnpackedDirectory,
    ["path", "sessionId", "isForced"]
  >;
  [ESpawnCommand.UNPACK_FILE]: IIpcCommandSignature<typeof spawnCommands.unpackFile, ["request", "jobId", "progress"]>;
}
