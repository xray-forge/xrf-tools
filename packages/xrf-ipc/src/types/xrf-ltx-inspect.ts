// Auto-generated rust bindings. Do not edit it manually.

import { LtxFinding } from "#/types/xrf-ltx-project";

/** Verification finding with the source line it belongs to. */
export type LtxAnchoredFinding = {
  /** One-based line in the finding's `file`, absent when none was found. */
  line: number | null;
} & LtxFinding;

/** Statement that writes a section or a field, as authored; a later patch can still override or delete it. */
export type LtxDeclaration = {
  /** Engine identity of the config holding the statement. */
  path: string;
  /** The mount that supplied that config, as the inventory names it. */
  source: string;
  /** Whether a loose file backs that config. */
  isPhysical: boolean;
  /** One-based line the statement was written on. */
  line: number;
  /** Section header above the statement, or the statement itself; absent for a key before the first header. */
  section: string | null;
  /** That header's operation prefix: empty, `!`, `@` or `!!`. */
  sectionOperation: string;
  /** Whether a prefix on the statement or its header makes it a DLTX patch, which standard LTX refuses. */
  isPatch: boolean;
} & LtxDeclarationStatement;

/**
 * Declaration search by section, field, value, or any combination; an empty query matches nothing.
 *
 * Names match whole, and a value matches as a case-sensitive substring of the text after `=`. A query naming only a
 * section matches headers; any other query matches field lines.
 */
export type LtxDeclarationQuery = {
  /** Section name without its brackets or operation prefix. */
  section: string | null;
  /** Case-sensitive field name without its operation prefix. */
  field: string | null;
  /** Text the written value must contain. */
  value: string | null;
  /** Whether section names ignore case, as `LtxDialect::is_folding_section_names` says; true for both shipped dialects. */
  isSectionCaseFolded: boolean;
};

/** Result of a declaration search across a project. */
export type LtxDeclarationSearch = {
  /** The query, echoed back. */
  query: LtxDeclarationQuery;
  /** Every matching statement, in the inventory's config order and then in document order. */
  declarations: Array<LtxDeclaration>;
  /** Configs that did not parse, so their declarations are unknown. */
  unreadable: Array<LtxUnreadableConfig>;
};

/** Every `kind` the `LtxDeclarationStatement` union is told apart by, so a switch or a comparison names one. */
export enum ELtxDeclarationStatement {
  /** A section header, with the parents it names. */
  SECTION = "section",
  /** A field line, with its operation prefix (empty, `!`, `>` or `<`) and its value as written, absent for a bare key. */
  FIELD = "field",
}

/** The statement a declaration search matched: a section header, or one field line. */
export type LtxDeclarationStatement =
  /** A section header, with the parents it names. */
  | { kind: "section"; parents: Array<string> }
  /** A field line, with its operation prefix (empty, `!`, `>` or `<`) and its value as written, absent for a bare key. */
  | { kind: "field"; name: string; operation: string; value: string | null };

/**
 * One config as written, judged against its resolution.
 *
 * It leaves out keys and values, which the text already shows, except those before the first header.
 */
export type LtxFileStructure = {
  /** Engine identity of the config. */
  path: string;
  /** Entry points whose resolution reaches this config, in project order; empty for an attachment. */
  entryPoints: Array<string>;
  sections: Array<LtxStructureSection>;
  /** Keys written before the first section header, in file order. */
  rootEntries: Array<LtxStructureEntry>;
  includes: Array<LtxStructureInclude>;
  /** Syntax error when the file did not parse, which leaves the other lists empty. */
  parseError: LtxStructureParseError | null;
};

/** Text of one config as lines, numbered as every other record numbers them. */
export type LtxFileText = {
  /** Engine identity of the config these lines came from. */
  path: string;
  /** Every line of the file, index `n` holding line `n + 1`. */
  lines: Array<string>;
  /**
   * Whether the lines came through the parser, which empties lines of only whitespace.
   *
   * Such lines may differ from the file's bytes. When false, the file did not parse and these are its raw lines.
   */
  isNormalized: boolean;
};

/** Every config of a project, with its role. */
export type LtxInventory = {
  /** Configs sorted by engine identity. */
  files: Array<LtxInventoryFile>;
};

/** One config and its place in the project. */
export type LtxInventoryFile = {
  /** Lower-case, backslash-separated engine identity. */
  path: string;
  /** Mount that supplied the config: a directory or an archive volume set. */
  source: string;
  /** Whether a loose file backs the config, so an editor could write to it. */
  isPhysical: boolean;
  /** Configs whose `#include` names it, in project order. */
  includedBy: Array<string>;
  role: LtxInventoryRole;
};

/** Every `kind` the `LtxInventoryRole` union is told apart by, so a switch or a comparison names one. */
export enum ELtxInventoryRole {
  /** Included by no other config, so it resolves on its own. */
  ENTRY_POINT = "entryPoint",
  /** Reached only through another config's `#include`; `included_by` names which. */
  INCLUDED = "included",
  /** A scheme declaration, whatever else it is; it is not itself verified against schemes. */
  SCHEME_FILE = "schemeFile",
  /** A patch for another config, as the dialect identified it. */
  ATTACHMENT = "attachment",
}

/** Role of a config in its project. */
export type LtxInventoryRole =
  /** Included by no other config, so it resolves on its own. */
  | { kind: "entryPoint" }
  /** Reached only through another config's `#include`; `included_by` names which. */
  | { kind: "included" }
  /** A scheme declaration, whatever else it is; it is not itself verified against schemes. */
  | { kind: "schemeFile" }
  /** A patch for another config, as the dialect identified it. */
  | { kind: "attachment" };

/** Dialect message about a root that still resolved: the serializable form of [`LtxResolutionDiagnostic`]. */
export type LtxResolvedDiagnostic = {
  section: string;
  /** Engine identity of the config the message is about, where the dialect named one. */
  file: string | null;
  message: string;
  /** Engine behaviour for the same input, where it differs from reporting it. */
  engineBehaviour: string | null;
};

/** One resolved field, with the origin of its value. */
export type LtxResolvedField = {
  key: string;
  value: string;
  origin: LtxResolvedFieldOrigin;
};

/** Every `kind` the `LtxResolvedFieldOrigin` union is told apart by, so a switch or a comparison names one. */
export enum ELtxResolvedFieldOrigin {
  /** Written in the body of the section that holds it. */
  DECLARED = "declared",
  /** Inherited from `section`, the ancestor that writes the value rather than the parent the header names. */
  INHERITED = "inherited",
  /** Won by load order, under a dialect that ranks statements. */
  LOADED = "loaded",
  /** Not recorded, because the resolution was not asked for origins. */
  UNRECORDED = "unrecorded",
}

/** Origin of a resolved field's value. */
export type LtxResolvedFieldOrigin =
  /** Written in the body of the section that holds it. */
  | { kind: "declared"; file: string | null }
  /** Inherited from `section`, the ancestor that writes the value rather than the parent the header names. */
  | { kind: "inherited"; section: string; file: string | null }
  /** Won by load order, under a dialect that ranks statements. */
  | { kind: "loaded"; file: string; depth: number; operation: string }
  /** Not recorded, because the resolution was not asked for origins. */
  | { kind: "unrecorded" };

/** Every section of a resolved root, without its fields. */
export type LtxResolvedIndex = {
  /** Engine identity of the resolved entry point. */
  entry: string;
  /** Name of the dialect that resolved it. */
  dialect: string;
  /** Sections in the dialect's order: authored order under standard LTX, name order under DLTX. */
  sections: Array<LtxResolvedIndexEntry>;
  diagnostics: Array<LtxResolvedDiagnostic>;
};

/** One resolved section as the index lists it. */
export type LtxResolvedIndexEntry = {
  name: string;
  /** Parents the header declared, read back from the declaring config because resolving flattens inheritance. */
  parents: Array<string>;
  fieldCount: number;
  /** Engine identity of the config whose header declared the section, where the dialect stamped one. */
  origin: string | null;
};

/** One resolved section, with its fields and their origins. */
export type LtxResolvedSection = {
  /** Engine identity of the entry point the section was resolved from. */
  entry: string;
  name: string;
  /** Parents the header declared, read back from the declaring config. */
  parents: Array<string>;
  /** Engine identity of the config whose header declared the section, where the dialect stamped one. */
  origin: string | null;
  /** Fields in resolved order: inherited ones first, then the section's own as written. */
  fields: Array<LtxResolvedField>;
};

/** Declaration of one field in a scheme. */
export type LtxSchemeFieldDeclaration = {
  /** Type as the scheme spells it, such as `u32`, `enum:pistol,rifle` or `condlist`. */
  dataType: string;
  isArray: boolean;
  isOptional: boolean;
  /** Whether this is the scheme's catch-all `*` rather than a named field. */
  isAny: boolean;
};

/** One row of a scheme report: a field's declaration and its resolved value. */
export type LtxSchemeFieldReport = {
  name: string;
  /** Declaration covering the field, absent when the scheme has none. */
  declared: LtxSchemeFieldDeclaration | null;
  /** Resolved value, absent for a declared field the section does not hold. */
  resolved: LtxResolvedField | null;
};

/** Report of one resolved section against its scheme, which may be inherited. */
export type LtxSectionSchemeReport = {
  /** Engine identity of the resolved entry point. */
  entry: string;
  section: string;
  /** The `$scheme` the resolved section carries, absent when it carries none. */
  scheme: string | null;
  /** Whether a scheme file declares that name; the verifier reports one that is undeclared. */
  isDeclared: boolean;
  /** Whether the scheme refuses fields it does not name and requires those it does not mark optional. */
  isStrict: boolean;
  /** Ancestor that writes the binding, absent when it is not inherited. */
  inheritedFrom: string | null;
  /** Every field the scheme declares and every field the section holds, merged. */
  fields: Array<LtxSchemeFieldReport>;
};

/** One key written before the first section header, as list configs declare their members. */
export type LtxStructureEntry = {
  /** One-based line the key was written on. */
  line: number;
  /** The key as written, which for a list is the whole line. */
  name: string;
  /** Whether the line has a value; list configs hold bare names. */
  hasValue: boolean;
};

/** One `#include` statement and the configs it reached. */
export type LtxStructureInclude = {
  /** One-based line the statement was written on. */
  line: number;
  /** The path or wildcard mask as authored. */
  statement: string;
  /** Engine identities the statement resolved to. Empty means it reached nothing. */
  resolved: Array<string>;
};

/** One parent named by a section header. */
export type LtxStructureParent = {
  name: string;
  /** Whether the resolution holds a section of this name. */
  resolves: boolean;
};

/** Syntax error that kept a config from parsing. */
export type LtxStructureParseError = {
  /** One-based line of the statement that does not parse. */
  line: number;
  /** One-based column of that statement. */
  column: number;
  message: string;
};

/** Scheme a resolved section is bound to. */
export type LtxStructureScheme = {
  name: string;
  /** Whether a scheme file declares it; the verifier reports one that is undeclared. */
  isDeclared: boolean;
};

/** One section header, with the parents and scheme the resolution gives it. */
export type LtxStructureSection = {
  /** One-based line the header was written on. */
  line: number;
  /** Name exactly as bracketed, padding included: `[ wpn_base ]` is not `[wpn_base]`, and nothing inherits it. */
  name: string;
  /** Operation prefix of the header: empty, `!`, `@` or `!!`. */
  operation: string;
  parents: Array<LtxStructureParent>;
  /** The scheme the resolved section is bound to, directly or through a parent. */
  scheme: LtxStructureScheme | null;
};

/** Config that did not parse, recorded so the declaration search can continue. */
export type LtxUnreadableConfig = {
  /** Engine identity of the config. */
  path: string;
  error: LtxStructureParseError;
};
