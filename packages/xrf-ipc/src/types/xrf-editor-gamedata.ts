// Auto-generated rust bindings. Do not edit it manually.

import {
  GamedataCompileResult,
  GamedataDecompileResult,
  GamedataProfile,
  GamedataTargets,
} from "#/types/xrf-asset-pipeline";
import { XrayEngineChoice } from "#/types/xrf-engine-target";
import { GamedataVerificationType } from "#/types/xrf-gamedata";
import { JobOutcome } from "#/types/xrf-job";
import { Status } from "#/types/xrf-report";

/** Compiling a rawdata tree into a gamedata. */
export const GAMEDATA_JOB_COMPILE = "gamedata.compile" as const;

/** Decompiling a gamedata into a rawdata tree. */
export const GAMEDATA_JOB_DECOMPILE = "gamedata.decompile" as const;

/** Verifying a gamedata project. */
export const GAMEDATA_JOB_VERIFY = "gamedata.verify" as const;

/** One check's verdict, as the desktop surface shows it. */
export type GamedataCheckSummary = {
  /** The check that ran. */
  check: GamedataVerificationType;
  status: Status;
  /** The check's own one-line verdict. */
  summary: string;
  findings: number;
  /** How long this check took, where it measured itself. */
  duration: number | null;
};

/** What a compile was asked to do. */
export type GamedataCompileRequest = {
  /** The rawdata tree a decompile wrote. */
  rawdata: string;
  /** The gamedata to write: a new directory, or one an earlier compile with the same profile wrote. */
  gamedata: string;
  profile: GamedataProfile;
  /** The kinds and levels to build; every unit where they name none. */
  targets: GamedataTargets;
  /** Whether the files of the gamedata no file of the rawdata gives are deleted. */
  isClean: boolean;
};

/**
 * How a compile ended: what it wrote where it finished, nothing where it was stopped first, the gamedata left as it
 * was.
 */
export type GamedataCompileSummary = {
  outcome: JobOutcome;
  result: GamedataCompileResult | null;
};

/** What a decompile was asked to do. */
export type GamedataDecompileRequest = {
  /** The gamedata to decompile, read as its own root. */
  gamedata: string;
  /** The rawdata tree to write: a new directory, or one an earlier decompile wrote. */
  rawdata: string;
};

/** How a decompile ended: what it wrote where it finished, nothing where it was stopped first. */
export type GamedataDecompileSummary = {
  outcome: JobOutcome;
  result: GamedataDecompileResult | null;
};

/** What a verification was asked to do. */
export type GamedataVerifyRequest = {
  /** Gamedata root to verify. */
  root: string;
  /** Checks to run, or nothing for every one this build knows. */
  checks: Array<GamedataVerificationType> | null;
  /** Whether a check that would warn should fail instead. */
  isStrict: boolean;
  /** The engine the tree is meant for, which configs the engines read differently are read as; detected on `auto`. */
  engine: XrayEngineChoice;
};

/** What a whole verification reports back to the desktop surface. */
export type GamedataVerifySummary = {
  /** Whether every selected check finished, or the run stopped before or inside a check. */
  outcome: JobOutcome;
  /** The aggregate verdict over the checks that ran. */
  status: Status;
  checks: Array<GamedataCheckSummary>;
  duration: number;
};
