import type {
  ICliArgument,
  ICliCommand,
  ICliDescription,
  ICliGroup,
  ICliRequiredChoice,
} from "#/reference/cli/cli-description";
import { findCommandGuides, type ICliGuide } from "#/reference/cli/cli-guides";
import { type IReferenceEntry, writeEntries, writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import {
  formatCode,
  formatLink,
  formatProse,
  formatSummary,
  formatTable,
  formatWords,
  joinWords,
  splitSummary,
} from "#/reference/reference-text";

/**
 * Creates every page of the CLI's reference, at addresses within its area: the groups by category, the options every
 * command shares, and a page for each group and each command.
 *
 * @param description - Description of the CLI.
 * @param readGuides - Returns the guides of a group by its name, for its commands to link.
 */
export function createCliPages(
  description: ICliDescription,
  readGuides: (slug: string) => ReadonlyArray<ICliGuide>
): Array<IReferencePage> {
  const { categories, groups, sharedOptions } = description;
  const sharedNames: string = joinWords(sharedOptions.map(({ id }) => `--${id}`));

  return [
    { path: "index", content: categories.map((category) => writeCategory(category, groups)).join("\n") },
    {
      path: "shared-options",
      content: `# Shared options\n\nEvery command takes these options.\n${sharedOptions
        .map((option) => writeEntry(createEntry(option), 2))
        .join("")}`,
    },
    ...groups.flatMap((group) => {
      const guides: ReadonlyArray<ICliGuide> = readGuides(group.slug);

      return [
        { path: `${group.slug}/index`, content: writeGroup(group) },
        ...group.commands.map((command) => ({
          path: `${group.slug}/${command.name}`,
          content: writeCommand(command, sharedNames, findCommandGuides(guides, command.fullName)),
        })),
      ];
    }),
  ];
}

function writeCategory(category: string, groups: ReadonlyArray<ICliGroup>): string {
  const rows: Array<Array<string>> = groups
    .filter((group) => group.category === category)
    .map(({ about, slug }) => [formatLink(slug, `./${slug}/index.md`), formatSummary(about)]);

  return `## ${category}\n\n${formatTable(["Group", "Purpose"], rows)}`;
}

function writeGroup({ about, commands, label, slug }: ICliGroup): string {
  const rows: Array<Array<string>> = commands.map((command) => [
    formatLink(command.name, `./${command.name}.md`),
    formatSummary(command.about),
  ]);

  return `# ${label} commands

${formatProse(about)}

${formatCode("txt", `xrf-cli ${slug} <command> [options]`)}

${formatTable(["Command", "Purpose"], rows)}`;
}

function writeCommand(command: ICliCommand, sharedNames: string, guides: ReadonlyArray<ICliGuide>): string {
  const [summary, details] = splitSummary(command.about);

  const texts: Array<string> = [
    `# \`${command.fullName}\``,
    formatProse(summary),
    formatProse(details),
    formatCode("txt", command.usage),
    ...command.requiredChoices.map(describeChoice),
    `It also takes the [shared options](../shared-options.md) ${sharedNames}.`,
    describeGuides(guides),
    ...(command.examples.length ? ["## Examples"] : []),
    ...command.examples.flatMap(({ about, line }) => [`${about}:`, formatCode("powershell", line)]),
  ];

  return [
    `${texts.filter(Boolean).join("\n\n")}\n`,
    writeEntries("Arguments", command.arguments.filter(({ isPositional }) => isPositional).map(createEntry), 2),
    writeEntries("Options", command.arguments.filter(({ isPositional }) => !isPositional).map(createEntry), 2),
  ].join("");
}

function describeGuides(guides: ReadonlyArray<ICliGuide>): string {
  const links: string = guides.map(({ name, title }) => `[${title}](../guides/${name}.md)`).join(", ");

  return links && `${guides.length > 1 ? "Guides" : "Guide"}: ${links}.`;
}

function describeChoice({ arguments: names, isMultiple }: ICliRequiredChoice): string {
  return `${isMultiple ? "At least one" : "One"} of ${joinWords(names)} is required.`;
}

function createEntry(argument: ICliArgument): IReferenceEntry {
  const isExplained: boolean = argument.values.some(({ help }) => help);

  return {
    name: argument.display,
    id: argument.id,
    isRequired: argument.isRequired,
    default: argument.defaultValue && `\`${argument.defaultValue}\``,
    takes: isExplained ? "" : formatWords(argument.values.map(({ name }) => name)),
    about: formatProse(argument.help ?? ""),
    words: isExplained ? argument.values.map(({ help, name }) => ({ name, about: help })) : [],
  };
}
