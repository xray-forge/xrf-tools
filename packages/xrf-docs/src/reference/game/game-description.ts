import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import type { IJsonSchema } from "#/reference/json-schema";
import type { IReferenceWord } from "#/reference/reference-entry";

/**
 * Runs that have a command or an option: every run, or development runs only.
 */
export type TGameAvailability = "release" | "development";

export interface IGameLaunchOption {
  /** Long name without its dashes, or the name of a positional argument. */
  name: string;
  help: string;
  value_name: string | null;
  possible_values: Array<string>;
  default: string | null;
  flag: boolean;
  required: boolean;
  availability: TGameAvailability;
}

export interface IGameVerb {
  name: string;
  about: string;
  arguments: Array<IGameLaunchOption>;
  options: Array<IGameLaunchOption>;
}

export interface IGameLaunch {
  /** Options of the bare command line, which opens the menu. */
  options: Array<IGameLaunchOption>;
  verbs: Array<IGameVerb>;
}

export interface IGameEnvironmentVariable {
  name: string;
  about: string;
  /** Values it takes, as Markdown. */
  takes: string;
  /** What applies when it is unset, as Markdown. */
  default: string;
}

export interface IGameConsoleCommand {
  /** A group with its verb, or one word. */
  name: string;
  about: string;
  availability: TGameAvailability;
  usage: string;
  input: IJsonSchema;
  /** Call that offers the command to tools, if any. */
  exposure: string | null;
}

export interface IGameConsole {
  commands: Array<IGameConsoleCommand>;
}

export interface IGameSetting {
  /** Dotted path. */
  name: string;
  about: string;
  schema: IJsonSchema;
  words: Array<IReferenceWord>;
  /** What `none` means, for a setting that may be unset. */
  unset: string | null;
  /** Default of each preset. */
  defaults: Record<string, string>;
}

export interface IGameSettings {
  presets: Array<string>;
  default_preset: string;
  settings: Array<IGameSetting>;
}

export interface IGameRead {
  name: string;
  about: string;
  input: IJsonSchema;
}

export interface IGameValue {
  schema: IJsonSchema;
  unit: string | null;
  /** Kind of definition whose name it is, if any. */
  reference: string | null;
  words: Array<IReferenceWord>;
}

/**
 * What a field holds: values, or the part that `part` names by its first path.
 */
export type TGameFieldShape =
  | { shape: "value" | "list" | "named_values"; value: IGameValue }
  | { shape: "reference_values"; kind: string; value: IGameValue }
  | { shape: "part"; part: string; optional: boolean }
  | { shape: "records" | "map"; part: string };

export type TGameField = TGameFieldShape & {
  name: string;
  about: string;
  default: string | null;
  required: boolean;
};

export interface IGameDefinitionVariants {
  /** Field whose word picks the variant. */
  field: string;
  /** A variant written as a call has it in `call`, with the names of its parameters: `give_item(entity, item)`. */
  variants: Array<{ name: string; call: string | null; fields: Array<TGameField> }>;
}

export interface IGameDefinitionPart {
  /** Path of each field that holds the part. The first names it, and is empty for the definition itself. */
  paths: [string, ...Array<string>];
  container: "single" | "list" | "map";
  about: string;
  fields: Array<TGameField>;
  variants: IGameDefinitionVariants | null;
}

export interface IGameDefinitionKind {
  name: string;
  /** The definition itself, then its parts. */
  parts: [IGameDefinitionPart, ...Array<IGameDefinitionPart>];
}

export interface IGameScriptFunction {
  name: string;
  kind: "condition" | "value" | "action";
  /** Object it is called on, its first argument, or null for a function about the world. */
  subject: { type: string; is_optional: boolean } | null;
  about: string;
  parameters: Array<TGameField>;
  /** Answer of a `value` function. An optional one may be missing for an object of the subject's type. */
  result: { value: IGameValue; is_optional: boolean } | null;
}

export interface IGameScriptEvent {
  name: string;
  about: string;
  /** Whether handlers may change or refuse it before it happens. */
  has_before_stage: boolean;
  /** An `object_type` is that of an entity, and null for another value. */
  fields: Array<{ name: string; type: string; object_type: string | null; is_optional: boolean }>;
}

export interface IGameScriptObjectType {
  name: string;
  about: string;
  /** Type it is a kind of, or null for that of every object. */
  parent: string | null;
}

export interface IGameScriptConstant {
  name: string;
  about: string;
  type: string;
}

export interface IGameScript {
  api_version: string;
  simulation: {
    /** A parent stands before its own types. */
    object_types: Array<IGameScriptObjectType>;
    constants: Array<IGameScriptConstant>;
    functions: Array<IGameScriptFunction>;
    events: Array<IGameScriptEvent>;
  };
}

/**
 * Description of the game's interfaces, as `xrf-game help --json` prints it.
 */
export interface IGameDescription {
  format_version: number;
  launch: IGameLaunch;
  environment: Array<IGameEnvironmentVariable>;
  console: IGameConsole;
  settings: IGameSettings;
  reads: Array<IGameRead>;
  script: IGameScript;
  definitions: Array<IGameDefinitionKind>;
}

/**
 * Reads the description committed in the site's package.
 *
 * @param root - Directory of the package.
 */
export function readGameDescription(root: string): IGameDescription {
  return JSON.parse(readFileSync(resolve(root, "descriptions/game.json"), "utf8"));
}
