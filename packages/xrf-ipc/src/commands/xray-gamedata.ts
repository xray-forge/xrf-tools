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
} from "#/types/xrf-editor-xray-gamedata";
import { JobProgress } from "#/types/xrf-job";

/** The wire name of every command of the `xray-gamedata` plugin. */
export enum EXrayGamedataCommand {
  COMPILE = "plugin:xray-gamedata|compile",
  DECOMPILE = "plugin:xray-gamedata|decompile",
  SURVEY = "plugin:xray-gamedata|survey",
  VERIFY_PROJECT = "plugin:xray-gamedata|verify_project",
}

/** Commands */
export const xrayGamedataCommands = {
  /**
   * Compiles a rawdata tree into a gamedata as `xrf-cli xray-gamedata compile` does. One compile runs at a time and can
   * be cancelled until it writes.
   */
  compile: (request: GamedataCompileRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<GamedataCompileSummary>(EXrayGamedataCommand.COMPILE, { request, jobId, progress }),
  /**
   * Decompiles a gamedata into a rawdata tree as `xrf-cli xray-gamedata decompile` does. One decompile runs at a time
   * and can be cancelled.
   */
  decompile: (request: GamedataDecompileRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<GamedataDecompileSummary>(EXrayGamedataCommand.DECOMPILE, { request, jobId, progress }),
  /**
   * Compares each kind and level of the `rawdata` tree with the `gamedata` compiled from it, building and writing
   * nothing.
   */
  survey: (rawdata: string, gamedata: string) =>
    __TAURI_INVOKE<GamedataSurvey>(EXrayGamedataCommand.SURVEY, { rawdata, gamedata }),
  /** Runs the selected checks over a gamedata project, one verification at a time. */
  verifyProject: (request: GamedataVerifyRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<GamedataVerifySummary>(EXrayGamedataCommand.VERIFY_PROJECT, { request, jobId, progress }),
};

/** What each command of the `xray-gamedata` plugin takes and resolves to, keyed by its wire name. */
export interface IXrayGamedataCommandSignatures {
  [EXrayGamedataCommand.COMPILE]: IIpcCommandSignature<
    typeof xrayGamedataCommands.compile,
    ["request", "jobId", "progress"]
  >;
  [EXrayGamedataCommand.DECOMPILE]: IIpcCommandSignature<
    typeof xrayGamedataCommands.decompile,
    ["request", "jobId", "progress"]
  >;
  [EXrayGamedataCommand.SURVEY]: IIpcCommandSignature<typeof xrayGamedataCommands.survey, ["rawdata", "gamedata"]>;
  [EXrayGamedataCommand.VERIFY_PROJECT]: IIpcCommandSignature<
    typeof xrayGamedataCommands.verifyProject,
    ["request", "jobId", "progress"]
  >;
}
