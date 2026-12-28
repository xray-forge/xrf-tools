import type { IGameConsole, IGameConsoleCommand } from "#/reference/game/game-description";
import { formatAbout } from "#/reference/game/game-text";
import { createSchemaEntries } from "#/reference/game/schema-entries";
import { groupBy } from "#/reference/group-by";
import type { IJsonSchema } from "#/reference/json-schema";
import { type IReferenceEntry, writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import { formatCode, formatLink, formatTable } from "#/reference/reference-text";

/**
 * Page of the commands that are alone in their group.
 */
const GENERAL: string = "general";

/**
 * Creates the pages of the console: the index, and a page for each group of commands.
 */
export function createConsolePages({ commands }: IGameConsole): Array<IReferencePage> {
  const groups: Map<string, Array<IGameConsoleCommand>> = groupBy(commands, ({ name }) => name.split(" ")[0]);
  const pages: Map<string, Array<IGameConsoleCommand>> = new Map([
    [GENERAL, [...groups.values()].filter((group) => group.length === 1).flat()],
    ...[...groups].filter(([, group]) => group.length > 1),
  ]);

  const rows: Array<Array<string>> = [...pages].map(([page, group]) => {
    const links: Array<string> = group.map((command) => formatLink(command.name, `./${page}.md#${getId(command)}`));

    return [`[${page}](./${page}.md)`, links.join(", ")];
  });

  return [
    { path: "console/index", content: formatTable(["Group", "Commands"], rows) },
    ...[...pages].map(([page, group]) => ({
      path: `console/${page}`,
      content: `# ${page === GENERAL ? "General" : `\`${page}\``} commands\n${group.map(writeCommand).join("")}`,
    })),
  ];
}

function getId({ name }: IGameConsoleCommand): string {
  return name.replaceAll(" ", "-");
}

function writeCommand(command: IGameConsoleCommand): string {
  const { about, availability, exposure, input, name, usage } = command;
  const id: string = getId(command);

  return [
    writeEntry({ name, id, about: formatAbout(about, availability) }, 2),
    `\n${formatCode("txt", `${name} ${usage}`.trim())}\n`,
    exposure ? `\nThe bridge offers it as the tool \`game_${exposure}\`.\n` : "",
    ...createArgumentEntries(input, id, usage).map((entry) => writeEntry(entry, 3)),
  ].join("");
}

/**
 * Creates the entries of a command's arguments, named and ordered as its usage writes them.
 */
function createArgumentEntries(input: IJsonSchema, owner: string, usage: string): Array<IReferenceEntry> {
  const words: Array<string> = usage.split(/\W+/);

  // A point is written as its numbers, not by its name, and comes before the words that follow it.
  function getPlace({ name }: IReferenceEntry): number {
    return Math.max(words.indexOf(name.split(/\W+/).find(Boolean) ?? ""), 0);
  }

  return createSchemaEntries(input, owner)
    .map((entry) => {
      if (input.properties?.[entry.name].type !== "boolean") {
        return { ...entry, name: `<${entry.name}>` };
      }

      // A flag is its own name typed or left out, and a switch is one of two words.
      return { ...entry, name: words.includes(entry.name) ? entry.name : "on|off", takes: undefined };
    })
    .sort((first, second) => getPlace(first) - getPlace(second));
}
