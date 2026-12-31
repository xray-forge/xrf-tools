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
  /** Resolved on its own: included by no other config, or chosen from a loop of includes that nothing else reaches. */
  ENTRY_POINT = "entryPoint",
  /** Reached only through another config's `#include`; `included_by` names which. */
  INCLUDED = "included",
  /** A file of schemas, whatever else it is; it is read together with the others and not resolved. */
  SCHEMA_FILE = "schemaFile",
  /** A patch for another config, as the dialect identified it. */
  ATTACHMENT = "attachment",
}

/** Role of a config in its project. */
export type LtxInventoryRole =
  /** Resolved on its own: included by no other config, or chosen from a loop of includes that nothing else reaches. */
  | { kind: "entryPoint" }
  /** Reached only through another config's `#include`; `included_by` names which. */
  | { kind: "included" }
  /** A file of schemas, whatever else it is; it is read together with the others and not resolved. */
  | { kind: "schemaFile" }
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

/** Schema that a resolved section takes. */
export type LtxSchemaBinding = {
  /** Name of the schema, with its `$`. */
  name: string;
  /** Description for a person, empty when none is written. */
  description: string;
  state: LtxSchemaBindingState;
  /** Origin of the `$schema` field, absent when the section's own name before the `@` gives the schema. */
  origin: LtxResolvedFieldOrigin | null;
};

/** Whether the schema that a section names is declared. */
export enum ELtxSchemaBindingState {
  DECLARED = "declared",
  /** No schema file declares the name, which verification reports. */
  UNDECLARED = "undeclared",
  /** The name is not found, but a schema file does not read and may declare it, so verification skips the section. */
  UNKNOWN = "unknown",
}

/** Every `ELtxSchemaBindingState` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LtxSchemaBindingState = `${ELtxSchemaBindingState}`;

/** Description in a schema of one word that a field takes. */
export type LtxSchemaEnumDescription = {
  word: string;
  description: string;
};

/** Declaration of one field in a schema. */
export type LtxSchemaFieldDeclaration = {
  /** Description for a person, empty when none is written. */
  description: string;
  /** Type in words, such as `u32`, `f32 above 0` or `a list of section`; a shared value is written out. */
  dataType: string;
  /** Words of the field that have a description. */
  enumDescriptions: Array<LtxSchemaEnumDescription>;
  /** Whether the field may be left out. */
  isOptional: boolean;
  /** Value of a field that is left out, absent when the schema states none. */
  default: string | null;
  /** Whether a pattern or `*` describes the field, rather than its own name. */
  isByPattern: boolean;
};

/** One row of a schema report: what the schema says of a field, and the field's resolved value. */
export type LtxSchemaFieldReport = {
  name: string;
  /** Absent when no schema describes the field. */
  declared: LtxSchemaFieldDeclaration | null;
  /** Absent for a described field the section does not hold. */
  resolved: LtxResolvedField | null;
  /** Problems of the field as verification finds them, each phrased with the field as its subject. */
  issues: Array<string>;
};

/** Report of one resolved section against the schema it takes. */
export type LtxSectionSchemaReport = {
  /** Engine identity of the resolved entry point. */
  entry: string;
  section: string;
  /** Absent when the section takes no schema. */
  schema: LtxSchemaBinding | null;
  /** Problems of the section as a whole, each phrased with the section as its subject. */
  issues: Array<string>;
  /** Every field the schema names, then the others the section holds. */
  fields: Array<LtxSchemaFieldReport>;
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

/** One section header, with the parents it names. */
export type LtxStructureSection = {
  /** One-based line the header was written on. */
  line: number;
  /** Name exactly as bracketed, padding included: `[ wpn_base ]` is not `[wpn_base]`, and nothing inherits it. */
  name: string;
  /** Operation prefix of the header: empty, `!`, `@` or `!!`. */
  operation: string;
  parents: Array<LtxStructureParent>;
};

/** Config that did not parse, recorded so the declaration search can continue. */
export type LtxUnreadableConfig = {
  /** Engine identity of the config. */
  path: string;
  error: LtxStructureParseError;
};
