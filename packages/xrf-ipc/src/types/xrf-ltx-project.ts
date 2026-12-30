// Auto-generated rust bindings. Do not edit it manually.

import { JobOutcome } from "#/types/xrf-job";

/** Problem in a config tree, with the entry point it was found under and the config it is about. */
export type LtxFinding = {
  kind: LtxFindingKind;
  /** Entry point whose resolution produced the finding, or the config itself for a problem of that file alone. */
  entry: string;
  /** Config to open, where one is known. */
  file: string | null;
  section: string | null;
  /** Field it is about, or `None` for the section as a whole. */
  field: string | null;
  message: string;
  /** Engine behaviour on the same input, where the dialect reports one. */
  engineBehaviour: string | null;
};

/** Kind of a finding. */
export enum ELtxFindingKind {
  /** A file that does not parse; the parser gives its line. */
  PARSE = "parse",
  /** A section that breaks its schema or names one that nothing declares, or a schema that is not declared validly. */
  SCHEMA = "schema",
  /** A dialect diagnostic, for a statement the engine loads and then silently ignores. */
  DIALECT = "dialect",
  /** A section that names a parent the engine has not loaded yet, which it refuses to start on. */
  INHERITANCE = "inheritance",
  /** An `#include` that reached no file, or a schema file. */
  INCLUDE = "include",
  /**
   * Keys above the first section header, which no engine loads; not raised for a config with no section at all, which
   * is a list read as data.
   */
  ROOT_KEYS = "rootKeys",
  /** An entry point that could not be resolved, so nothing reached through it was checked. */
  UNREADABLE = "unreadable",
}

/** Every `ELtxFindingKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LtxFindingKind = `${ELtxFindingKind}`;

export type LtxProjectFormatResult = {
  /** Whether the run finished or was stopped between files. */
  outcome: JobOutcome;
  /** Duration of the run, measured from the creation of the job handle. */
  duration: number;
  /** Part of `duration` that had passed when the per-file work began. */
  startupDuration: number;
  invalidFiles: number;
  toFormat: Array<string>;
  totalFiles: number;
  validFiles: number;
};

export type LtxProjectVerifyResult = {
  /** Whether the run finished or was stopped between files; a stopped run has only the findings reached so far. */
  outcome: JobOutcome;
  checkedFields: number;
  checkedSections: number;
  /** Duration of the run, measured from the creation of the job handle. */
  duration: number;
  /** Part of `duration` that had passed when the per-file work began. */
  startupDuration: number;
  /** Problems of the project, any of which fails the verification. */
  findings: Array<LtxFinding>;
  invalidSections: number;
  skippedSections: number;
  totalFiles: number;
  totalSections: number;
  validSections: number;
};
