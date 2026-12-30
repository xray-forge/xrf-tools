// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { GamedataSurvey } from "#/types/xray-asset-pipeline";
import {
  GamedataCompileRequest,
  GamedataCompileSummary,
  GamedataDecompileRequest,
  GamedataDecompileSummary,
  GamedataVerifyRequest,
  GamedataVerifySummary,
} from "#/types/xrf-editor-gamedata";
import { JobProgress } from "#/types/xrf-job";

/** The wire name of every command of the `gamedata` plugin. */
export enum EGamedataCommand {
  COMPILE = "plugin:gamedata|compile",
  DECOMPILE = "plugin:gamedata|decompile",
  SURVEY = "plugin:gamedata|survey",
  VERIFY_PROJECT = "plugin:gamedata|verify_project",
}

/** Commands */
export const gamedataCommands = {
  /**
   * Compiles a rawdata tree into a gamedata as `xrf-cli xray-gamedata compile` does. One compile runs at a time and can
   * be cancelled until it writes.
   */
  compile: (request: GamedataCompileRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<GamedataCompileSummary>(EGamedataCommand.COMPILE, { request, jobId, progress }),
  /**
   * Decompiles a gamedata into a rawdata tree as `xrf-cli xray-gamedata decompile` does. One decompile runs at a time
   * and can be cancelled.
   */
  decompile: (request: GamedataDecompileRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<GamedataDecompileSummary>(EGamedataCommand.DECOMPILE, { request, jobId, progress }),
  /**
   * Compares each kind and level of the `rawdata` tree with the `gamedata` compiled from it, building and writing
   * nothing.
   */
  survey: (rawdata: string, gamedata: string) =>
    __TAURI_INVOKE<GamedataSurvey>(EGamedataCommand.SURVEY, { rawdata, gamedata }),
  /** Runs the selected checks over a gamedata project, one verification at a time. */
  verifyProject: (request: GamedataVerifyRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<GamedataVerifySummary>(EGamedataCommand.VERIFY_PROJECT, { request, jobId, progress }),
};

/** What each command of the `gamedata` plugin takes and resolves to, keyed by its wire name. */
export interface IGamedataCommandSignatures {
  [EGamedataCommand.COMPILE]: IIpcCommandSignature<typeof gamedataCommands.compile, ["request", "jobId", "progress"]>;
  [EGamedataCommand.DECOMPILE]: IIpcCommandSignature<
    typeof gamedataCommands.decompile,
    ["request", "jobId", "progress"]
  >;
  [EGamedataCommand.SURVEY]: IIpcCommandSignature<typeof gamedataCommands.survey, ["rawdata", "gamedata"]>;
  [EGamedataCommand.VERIFY_PROJECT]: IIpcCommandSignature<
    typeof gamedataCommands.verifyProject,
    ["request", "jobId", "progress"]
  >;
}
