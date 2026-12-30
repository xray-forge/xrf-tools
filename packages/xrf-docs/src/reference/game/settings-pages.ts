import type { IGameSetting, IGameSettings } from "#/reference/game/game-description";
import { groupBy } from "#/reference/group-by";
import { describeSchema } from "#/reference/json-schema";
import { type IReferenceEntry, type IReferenceWord, writeEntry, writeEntryIndex } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import { formatLink, formatProse, formatTable, formatWords } from "#/reference/reference-text";

/**
 * Group that is too large for one page, so each section of it has its own.
 */
const SPLIT_GROUP: string = "view";

/**
 * Value that unsets a setting.
 */
const UNSET: string = "none";

/**
 * Creates the pages of the settings: an index, a page for each group, and one for each section of the large group.
 */
export function createSettingsPages(description: IGameSettings): Array<IReferencePage> {
  const groups: Map<string, Array<IGameSetting>> = groupByName(description.settings, ({ name }) => name.split(".")[0]);

  return [
    { path: "settings/index", content: writeIndex(description, groups) },
    ...[...groups].flatMap(([group, settings]) =>
      group === SPLIT_GROUP
        ? createSectionPages(group, settings, description.presets)
        : [{ path: `settings/${group}`, content: writePage(group, settings, description.presets) }]
    ),
  ];
}

function createSectionPages(
  group: string,
  settings: ReadonlyArray<IGameSetting>,
  presets: ReadonlyArray<string>
): Array<IReferencePage> {
  const sections: Map<string, Array<IGameSetting>> = groupByName(settings.filter(isInSection), getSectionName);
  const links: string = [...sections.keys()].map((section) => formatLink(section, `./${section}.md`)).join(", ");

  return [
    {
      path: `settings/${group}/index`,
      content: writePage(
        group,
        settings.filter((setting) => !isInSection(setting)),
        presets,
        `\nEach section of the group has a page: ${links}.\n`
      ),
    },
    ...[...sections].map(([section, own]) => ({
      path: `settings/${group}/${section}`,
      content: writePage(`${group}.${section}`, own, presets),
    })),
  ];
}

function writeIndex(
  { default_preset: preset, presets }: IGameSettings,
  groups: ReadonlyMap<string, ReadonlyArray<IGameSetting>>
): string {
  const rows: Array<Array<string>> = [...groups].map(([group, settings]) => {
    const page: string = group === SPLIT_GROUP ? `./${group}/index.md` : `./${group}.md`;

    const links: Array<string> = [...groupBy(settings, getSectionName)].map(([name, [first]]) =>
      formatLink(
        name,
        group === SPLIT_GROUP && isInSection(first) ? `./${group}/${name}.md` : `${page}#${getAnchor(first)}`
      )
    );

    return [formatLink(group, page), links.join(", ")];
  });

  return `Defaults come from the [preset](../command-line/shared-options.md#preset): ${formatWords(presets)}. Without a choice, \
the game uses \`${preset}\`. Where their defaults differ, each is named.

${formatTable(["Group", "Settings and sections"], rows)}`;
}

function writePage(
  path: string,
  settings: ReadonlyArray<IGameSetting>,
  presets: ReadonlyArray<string>,
  text: string = ""
): string {
  const entries: Array<IReferenceEntry> = settings.map((setting) => createEntry(setting, presets));

  return [
    `# \`${path}\` settings\n${text}`,
    writeEntryIndex("Setting", entries),
    ...entries.map((entry) => writeEntry(entry, 2)),
  ].join("");
}

function createEntry(setting: IGameSetting, presets: ReadonlyArray<string>): IReferenceEntry {
  const { about, name, schema, unset } = setting;
  // A setting whose words only a running game knows, such as its GPUs, describes them.
  const takes: string = schema.description ?? describeSchema(schema);
  const hasWords: boolean = setting.words.length > 0;

  // The meaning of an unset value stands among those of the words, or on its own without any.
  const words: Array<IReferenceWord> =
    unset !== null && hasWords ? [...setting.words, { name: UNSET, about: unset }] : setting.words;

  return {
    name,
    id: getAnchor(setting),
    default: formatDefault(setting, presets),
    takes: unset === null ? takes : `${takes}, or \`${UNSET}\``,
    isListed: hasWords && schema.enum !== undefined,
    note: unset !== null && !hasWords ? `\`${UNSET}\`: ${formatProse(unset)}` : undefined,
    about: formatProse(about),
    words,
  };
}

/**
 * Formats the default of a setting in each preset, once when they agree.
 */
function formatDefault({ defaults }: IGameSetting, presets: ReadonlyArray<string>): string {
  const values: Array<string> = presets.map((preset) => (defaults[preset] ? `\`${defaults[preset]}\`` : "empty"));

  return new Set(values).size === 1
    ? values[0]
    : presets.map((preset, index) => `${values[index]} in ${preset}`).join(", ");
}

/**
 * Returns the anchor of a setting: its path, without the brackets around a part that stands for any name.
 */
function getAnchor({ name }: IGameSetting): string {
  return name.replaceAll(/[<>]/g, "");
}

/**
 * Returns the second word of a setting's path: a section of its group, or the setting itself.
 */
function getSectionName({ name }: IGameSetting): string {
  return name.split(".")[1] ?? name;
}

function isInSection({ name }: IGameSetting): boolean {
  return name.split(".").length > 2;
}

/**
 * Groups settings by a word of their paths, the groups by name.
 */
function groupByName(
  settings: ReadonlyArray<IGameSetting>,
  getName: (setting: IGameSetting) => string
): Map<string, Array<IGameSetting>> {
  return new Map([...groupBy(settings, getName)].sort(([first], [second]) => (first < second ? -1 : 1)));
}
