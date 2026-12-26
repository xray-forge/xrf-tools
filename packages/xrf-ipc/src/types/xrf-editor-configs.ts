// Auto-generated rust bindings. Do not edit it manually.

import {
  LtxAnchoredFinding,
  LtxDeclarationSearch,
  LtxFileStructure,
  LtxFileText,
  LtxInventory,
} from "#/types/xrf-ltx-inspect";
import { SessionId } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";

/** Checking that a directory's configs are formatted, writing nothing. */
export const CONFIGS_JOB_CHECK_FORMAT = "configs.check-format" as const;

/** Formatting a directory's configs as one commit. */
export const CONFIGS_JOB_FORMAT = "configs.format" as const;

/** Verifying a directory's configs. */
export const CONFIGS_JOB_VERIFY = "configs.verify" as const;

/**
 * Result of a declaration search over the open project, cut to the first `MAXIMUM_DECLARATIONS` in project order.
 *
 * A common field or an empty value matches hundreds of thousands of statements on a modded installation; a narrower
 * query shows the rest.
 */
export type ConfigsDeclarationSearch = {
  /** Search result with its declarations cut to the first ones in project order. */
  search: LtxDeclarationSearch;
  /** Number of matching declarations before the cut. */
  total: number;
};

/** Config as the authored view shows it. */
export type ConfigsDocument = {
  text: LtxFileText;
  structure: LtxFileStructure;
  /** Problems of the file itself: a parse error, an `#include` that reaches nothing, or keys before the first header. */
  findings: Array<LtxAnchoredFinding>;
};

/**
 * Search for where the open project writes a section, field or value; an empty criterion counts as not given.
 *
 * Whether section names ignore case comes from the project's dialect.
 */
export type ConfigsFindDeclarationsRequest = {
  /** Open project to search; a closed one is refused. */
  sessionId: SessionId;
  /** Section name without brackets or operation prefix. */
  section: string | null;
  /** Field name without operation prefix. */
  field: string | null;
  /** Text a written value must contain. */
  value: string | null;
};

/** Request to format configs or check their format. */
export type ConfigsFormatRequest = {
  /** Trees to search, each with its mount mode. */
  roots: XrayRoots;
  /** Scope inside those trees, or null for all of them. */
  prefix: string | null;
};

/** Request to list from one resolved root of an open project. */
export type ConfigsListRequest = {
  /** Open project to read; a closed one is refused. */
  sessionId: SessionId;
  /** Engine identity of the entry point to resolve. */
  entry: string;
};

/** Request to open a configs project. */
export type ConfigsOpenRequest = {
  sessionId: SessionId;
  /** Trees to search, each with its mount mode. */
  roots: XrayRoots;
  /** Scope inside those trees, or null for all of them. */
  prefix: string | null;
  /** Whether to resolve configs with the DLTX patch dialect. */
  isDltx: boolean;
};

/** Description of an opened configs project. */
export type ConfigsProjectDescriptor = {
  /** Searched trees as the backend resolved them, so a reload can restore the same project. */
  roots: XrayRoots;
  /** Scope inside those trees, or null for all of them. */
  prefix: string | null;
  /** Whether configs resolve with the DLTX patch dialect. */
  isDltx: boolean;
  /** Host path of the project, for display. */
  root: string;
  /** Every config of the project and its role. */
  inventory: LtxInventory;
  /**
   * Names of the section schemes declared in the project's `*.scheme.ltx` files.
   *
   * Sent once per open rather than per document, since every structure is judged against the same set.
   */
  declaredSchemes: Array<string>;
};

/** Request to read one config of an open project. */
export type ConfigsReadDocumentRequest = {
  /** Open project to read; a closed one is refused. */
  sessionId: SessionId;
  /** Engine identity of the config to read. */
  path: string;
};

/** Request to judge one section of a resolved root by its scheme. */
export type ConfigsReadSectionSchemeRequest = {
  /** Open project to read; a closed one is refused. */
  sessionId: SessionId;
  /** Engine identity of the entry point the section belongs to. */
  entry: string;
  /** Section to judge, named as in the index. */
  section: string;
};

/** Request to read sections of a resolved root. */
export type ConfigsReadSectionsRequest = {
  /** Open project to read; a closed one is refused. */
  sessionId: SessionId;
  /** Engine identity of the entry point the sections belong to. */
  entry: string;
  /** Sections to read, named as in the index. */
  names: Array<string>;
};

/** Request to verify configs. */
export type ConfigsVerifyRequest = {
  /** Trees to search, each with its mount mode. */
  roots: XrayRoots;
  /** Scope inside those trees, or null for all of them. */
  prefix: string | null;
  /** Whether to resolve configs with the DLTX patch dialect. */
  isDltx: boolean;
  /**
   * Whether to also report what breaks only on a case-sensitive file system, such as an include with another case.
   *
   * The vanilla game data has such includes.
   */
  isStrict: boolean;
};
