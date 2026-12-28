import type { IGameLaunch, IGameLaunchOption } from "#/reference/game/game-description";
import { formatAbout } from "#/reference/game/game-text";
import { groupBy } from "#/reference/group-by";
import { type IReferenceEntry, writeEntries, writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import {
  formatCode,
  formatLink,
  formatProse,
  formatSummary,
  formatTable,
  formatWords,
} from "#/reference/reference-text";

/**
 * Command line that a page describes: the bare one or a verb's.
 */
interface ICommandLine {
  /** Name of the page that describes it. */
  page: string;
  /** Words that start it. */
  words: string;
  /** Link to its description, from another page of the command line. */
  link: string;
  about: string;
  arguments: Array<IGameLaunchOption>;
  options: Array<IGameLaunchOption>;
}

/**
 * Option that several command lines take with one meaning.
 */
interface ISharedOption {
  option: IGameLaunchOption;
  lines: Array<ICommandLine>;
}

/**
 * Creates the pages of the command line: the index, the options that several verbs share, and a page for each verb.
 */
export function createCommandLinePages({ options, verbs }: IGameLaunch): Array<IReferencePage> {
  const bare: ICommandLine = {
    page: "index",
    words: "xrf-game",
    link: formatLink("xrf-game", "./index.md#xrf-game"),
    about: "Opens the menu.",
    arguments: [],
    options: options.filter(isDescribed),
  };

  const lines: Array<ICommandLine> = verbs.map((verb) => ({
    page: verb.name,
    words: `xrf-game ${verb.name}`,
    link: formatLink(verb.name, `./${verb.name}.md`),
    about: verb.about,
    arguments: verb.arguments,
    options: verb.options.filter(isDescribed),
  }));

  const shared: Array<ISharedOption> = listSharedOptions([bare, ...lines]);
  const rows: Array<Array<string>> = lines.map(({ about, link }) => [link, formatSummary(about)]);

  return [
    {
      path: `command-line/${bare.page}`,
      content: `${formatTable(["Command", "Purpose"], rows)}
## \`${bare.words}\` {#xrf-game}

${writeCommandLine(bare, shared, 3)}`,
    },
    {
      path: "command-line/shared-options",
      content: `# Shared options\n\nOptions that several commands take with the same meaning.\n${shared
        .map(writeSharedOption)
        .join("")}`,
    },
    ...lines.map((line) => ({
      path: `command-line/${line.page}`,
      content: `# \`${line.words}\`\n\n${writeCommandLine(line, shared, 2)}`,
    })),
  ];
}

/**
 * Returns whether the pages describe an option: every program has `--help` and `--version`.
 */
function isDescribed({ name }: IGameLaunchOption): boolean {
  return name !== "help" && name !== "version";
}

/**
 * Lists the shared options in the order the help first names them, without one that means something else to a verb.
 */
function listSharedOptions(lines: ReadonlyArray<ICommandLine>): Array<ISharedOption> {
  const taken: Array<{ line: ICommandLine; option: IGameLaunchOption }> = lines.flatMap((line) =>
    line.options.map((option) => ({ line, option }))
  );

  return [...groupBy(taken, ({ option }) => option.name).values()]
    .filter((same) => same.length > 1 && new Set(same.map(({ option }) => JSON.stringify(option))).size === 1)
    .map((same) => ({ option: same[0].option, lines: same.map(({ line }) => line) }));
}

function writeSharedOption({ lines, option }: ISharedOption): string {
  const entry: IReferenceEntry = createOptionEntry(option);

  return writeEntry({ ...entry, about: `${entry.about}\n\nTaken by ${lines.map(({ link }) => link).join(", ")}.` }, 2);
}

/**
 * Writes a purpose, a usage, the shared options it takes, then the entries of the rest under headings of the given level.
 */
function writeCommandLine(line: ICommandLine, shared: ReadonlyArray<ISharedOption>, level: number): string {
  const sharedNames: Array<string> = shared.map(({ option }) => option.name);
  const own: Array<IGameLaunchOption> = line.options.filter(({ name }) => !sharedNames.includes(name));

  const usage: Array<string> = [
    line.words,
    ...line.arguments.map((argument) =>
      argument.required ? `<${getValueName(argument)}>` : `[${getValueName(argument)}]`
    ),
    ...(line.options.length ? ["[OPTIONS]"] : []),
  ];

  const links: Array<string> = line.options
    .filter(({ name }) => sharedNames.includes(name))
    .map(({ name }) => formatLink(`--${name}`, `./shared-options.md#${name}`));

  return [
    `${formatProse(line.about)}\n\n${formatCode("txt", usage.join(" "))}\n`,
    links.length ? `\nShared options: ${links.join(", ")}.\n` : "",
    writeEntries("Arguments", line.arguments.map(createArgumentEntry), level),
    writeEntries("Options", own.map(createOptionEntry), level),
  ].join("");
}

function createArgumentEntry(argument: IGameLaunchOption): IReferenceEntry {
  return createEntry(`<${getValueName(argument)}>`, argument);
}

function createOptionEntry(option: IGameLaunchOption): IReferenceEntry {
  return createEntry(option.flag ? `--${option.name}` : `--${option.name} <${getValueName(option)}>`, option);
}

function createEntry(name: string, option: IGameLaunchOption): IReferenceEntry {
  return {
    name,
    id: option.name,
    isRequired: option.required,
    default: option.default && `\`${option.default}\``,
    takes: formatWords(option.possible_values),
    about: formatAbout(option.help, option.availability),
  };
}

/**
 * Returns the name that stands for the value of an option.
 */
function getValueName({ name, value_name: valueName }: IGameLaunchOption): string {
  return valueName ?? name;
}
