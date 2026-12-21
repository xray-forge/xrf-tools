// Auto-generated rust bindings. Do not edit it manually.

/** The engine a game data tree targets, which decides how its configs are read where the engines disagree. */
export enum EXrayEngine {
  /** The stock Call of Pripyat engine (`xray-16`) and the builds that read configs as it does. */
  VANILLA = "vanilla",
  /** The extended engine, whose readers add sun tables, weather cycles and other keys the stock engine ignores. */
  EXTENDED = "extended",
}

/** Every `EXrayEngine` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayEngine = `${EXrayEngine}`;

/** Which engine a caller asks a tree to be read as: one it names, or whatever the tree shows. */
export enum EXrayEngineChoice {
  /** Detected from the tree's installation layout and data. */
  AUTO = "auto",
  /** The stock Call of Pripyat engine, whatever the tree shows. */
  VANILLA = "vanilla",
  /** The extended engine, whatever the tree shows. */
  EXTENDED = "extended",
}

/** Every `EXrayEngineChoice` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayEngineChoice = `${EXrayEngineChoice}`;

/** What decided a tree's engine. */
export enum EXrayEngineEvidence {
  /** The caller named the engine. */
  NAMED = "named",
  /** An extended engine launcher or renderer executable beside `fsgame.ltx`. */
  EXTENDED_EXECUTABLES = "extendedExecutables",
  /** The installation's fsgame file declares `$warfare_presets$`. */
  EXTENDED_FSGAME = "extendedFsgame",
  /** `configs/environment/dynamic_weather_graphs.ltx` has a `[weather_cycles]` section. */
  ATMOSFEAR_CYCLES = "atmosfearCycles",
  /** No sign of the extended engine was found. */
  NO_SIGNS = "noSigns",
}

/** Every `EXrayEngineEvidence` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type XrayEngineEvidence = `${EXrayEngineEvidence}`;

/** The engine a tree is read as, and what decided it. */
export type XrayEngineResolution = {
  engine: XrayEngine;
  evidence: XrayEngineEvidence;
  /** The file or logical path that showed it, where one did. */
  subject: string | null;
};
