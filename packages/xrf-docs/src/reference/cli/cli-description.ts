import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export interface ICliArgumentValue {
  name: string;
  help: string | null;
}

export interface ICliArgument {
  /** Long flag without its dashes, or the name of a positional argument's value. */
  id: string;
  /** Every flag of the argument with its value, such as `-d, --dest <dest>`. */
  display: string;
  help: string | null;
  isPositional: boolean;
  isRequired: boolean;
  defaultValue: string | null;
  values: Array<ICliArgumentValue>;
}

/**
 * Arguments of which a command requires at least one.
 */
export interface ICliRequiredChoice {
  arguments: Array<string>;
  /** Whether several can be given together. */
  isMultiple: boolean;
}

export interface ICliCommand {
  name: string;
  /** Name with the program and the group, as typed. */
  fullName: string;
  about: string;
  usage: string;
  examples: Array<{ about: string; line: string }>;
  requiredChoices: Array<ICliRequiredChoice>;
  arguments: Array<ICliArgument>;
}

export interface ICliGroup {
  slug: string;
  label: string;
  about: string;
  category: string | null;
  commands: Array<ICliCommand>;
}

/**
 * Description of the CLI, as `xrf-cli docs describe` writes it.
 */
export interface ICliDescription {
  /** Titles of the categories that groups are listed under, in order. */
  categories: Array<string>;
  /** Options every command takes. */
  sharedOptions: Array<ICliArgument>;
  groups: Array<ICliGroup>;
}

/**
 * Reads the description committed in the site's package.
 *
 * @param root - Directory of the package.
 */
export function readCliDescription(root: string): ICliDescription {
  return JSON.parse(readFileSync(resolve(root, "descriptions/cli.json"), "utf8"));
}
