// Auto-generated rust bindings. Do not edit it manually.

import {
  GamedataCompileResult,
  GamedataDecompileResult,
  GamedataProfile,
  GamedataTargets,
} from "#/types/xray-asset-pipeline";
import { GamedataVerificationType } from "#/types/xray-gamedata";
import { XrayEngineChoice } from "#/types/xrf-engine-target";
import { JobOutcome } from "#/types/xrf-job";
import { Status } from "#/types/xrf-report";

/** Job that compiles a rawdata tree into a gamedata. */
export const XRAY_GAMEDATA_JOB_COMPILE = "xray-gamedata.compile" as const;

/** Job that decompiles a gamedata into a rawdata tree. */
export const XRAY_GAMEDATA_JOB_DECOMPILE = "xray-gamedata.decompile" as const;

/** Job that verifies a gamedata project. */
export const XRAY_GAMEDATA_JOB_VERIFY = "xray-gamedata.verify" as const;

/** Verdict of one check. */
export type GamedataCheckSummary = {
  /** Check that ran. */
  check: GamedataVerificationType;
  status: Status;
  /** One-line verdict of the check. */
  summary: string;
  findings: number;
  /** Duration of the check, when it measured itself. */
  duration: number | null;
};

/** Request to compile a rawdata tree into a gamedata. */
export type GamedataCompileRequest = {
  /** Rawdata tree that a decompile wrote. */
  rawdata: string;
  /** Gamedata to write: a new directory, or one an earlier compile with the same profile wrote. */
  gamedata: string;
  profile: GamedataProfile;
  /** Kinds and levels to build; all of them when empty. */
  targets: GamedataTargets;
  /** Whether to delete gamedata files that no rawdata file produces. */
  isClean: boolean;
};

/** Outcome of a compile, with its result when it completed. A cancelled compile leaves the gamedata unchanged. */
export type GamedataCompileSummary = {
  outcome: JobOutcome;
  result: GamedataCompileResult | null;
};

/** Request to decompile a gamedata into a rawdata tree. */
export type GamedataDecompileRequest = {
  /** Gamedata to decompile, read as a complete root. */
  gamedata: string;
  /** Rawdata tree to write: a new directory, or one an earlier decompile wrote. */
  rawdata: string;
};

/** Outcome of a decompile, with its result when it completed. */
export type GamedataDecompileSummary = {
  outcome: JobOutcome;
  result: GamedataDecompileResult | null;
};

/** Request to verify a gamedata project. */
export type GamedataVerifyRequest = {
  /** Gamedata root to verify. */
  root: string;
  /** Checks to run, or `None` for every check. */
  checks: Array<GamedataVerificationType> | null;
  /** Whether a check that would warn fails instead. */
  isStrict: boolean;
  /** Engine the tree is made for, which decides how engine-specific configs are read; `auto` detects it. */
  engine: XrayEngineChoice;
};

/** Result of a gamedata verification. */
export type GamedataVerifySummary = {
  /** Whether every selected check finished, or the run was cancelled. */
  outcome: JobOutcome;
  /** Combined verdict of the checks that ran. */
  status: Status;
  checks: Array<GamedataCheckSummary>;
  duration: number;
};
