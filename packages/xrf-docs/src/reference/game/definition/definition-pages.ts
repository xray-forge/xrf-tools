import { writeDefinitionTemplate } from "#/reference/game/definition/definition-template";
import { describeDefinitionValue, isWord, joinPath } from "#/reference/game/definition/definition-text";
import type {
  IGameDefinitionKind,
  IGameDefinitionPart,
  IGameValue,
  TGameField,
} from "#/reference/game/game-description";
import { getValue } from "#/reference/game/game-text";
import { type IReferenceEntry, writeEntry, writeEntryIndex } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import {
  formatCode,
  formatLink,
  formatProse,
  formatSummary,
  formatTable,
  formatWords,
  joinWords,
} from "#/reference/reference-text";

/**
 * Section of a page: the fields of the definition, of a part of it, or those that a word adds to a part.
 */
interface ISection {
  /** Heading and text above the entries, empty for the definition itself. */
  introduction: string;
  /** Level of the entries' headings. */
  level: number;
  entries: Array<IReferenceEntry>;
  /** Whether the fields belong to one word of another field, so that sections of the same part repeat their names. */
  isVariant: boolean;
}

/**
 * Most paths a section lists as holding the same fields.
 */
const NAMED_PATHS: number = 4;

/**
 * Most words an entry names among what it takes, above the list of them all.
 */
const NAMED_WORDS: number = 5;

/**
 * What a field of a part stands under: a record its number, a part of a map its name.
 */
const HOLDER: Record<IGameDefinitionPart["container"], string> = { single: "", list: ".1", map: ".name" };

/**
 * Creates the pages of the kinds of definition: the index, and a page for each kind.
 */
export function createDefinitionPages(kinds: ReadonlyArray<IGameDefinitionKind>): Array<IReferencePage> {
  const rows: Array<Array<string>> = kinds.map(({ name, parts }) => [
    formatLink(name, `./${name}.md`),
    formatSummary(parts[0].about),
  ]);

  return [
    { path: "definitions/index", content: formatTable(["Kind", "Purpose"], rows) },
    ...kinds.map((kind) => ({ path: `definitions/${kind.name}`, content: writeKind(kind) })),
  ];
}

function writeKind(kind: IGameDefinitionKind): string {
  const sections: Array<ISection> = listSections(kind);

  const indexed: Array<IReferenceEntry> = sections
    .filter(({ isVariant }) => !isVariant)
    .flatMap(({ entries }) => entries);

  return `# \`${kind.name}\` definitions

${formatProse(kind.parts[0].about)}

${formatCode("ltx", `[${kind.name}.<name>]`)}

## Template {#kind-template}

::: details Every field of the kind
${formatCode("ltx", writeDefinitionTemplate(kind))}
:::

## Fields {#kind-fields}
${writeEntryIndex("Field", indexed)}${sections
    .flatMap(({ entries, introduction, level }) => [introduction, ...entries.map((entry) => writeEntry(entry, level))])
    .join("")}`;
}

function listSections({ parts }: IGameDefinitionKind): Array<ISection> {
  // Address of the entry that lists some words, by those words: a later field that takes the same ones links to it.
  const listed: Map<string, string> = new Map();

  return parts.flatMap((part) => {
    const owner: string = `${part.paths[0]}${HOLDER[part.container]}`;

    return [
      {
        introduction: part.paths[0] && writeIntroduction(part),
        level: 3,
        entries: part.fields.map((field) => createEntry(field, owner, owner, listed)),
        isVariant: false,
      },
      ...(part.variants?.variants ?? []).map(({ call, fields, name }) => {
        const id: string = `${owner}.${name}`;
        const picker: string = `${part.variants?.field} = ${name}`;

        return {
          introduction: call
            ? `\n### \`${name}\` {#${id}}\n\nWritten \`${owner} = ${call}\`. A patch changes one of its values by its path.\n`
            : `\n### \`${picker}\` {#${id}}\n\nFields beside \`${owner}.${picker}\`.\n`,
          level: 4,
          entries: fields.map((field) => createEntry(field, owner, id, listed)),
          isVariant: true,
        };
      }),
    ];
  });
}

/**
 * Writes the heading of a part and what its fields have in common.
 */
function writeIntroduction({ about, container, paths, variants }: IGameDefinitionPart): string {
  const [path] = paths;

  const texts: Array<string> = [
    `## Fields of \`${path}\` {#${getSectionId(path)}}`,
    formatProse(about),
    {
      single: "",
      list: variants?.variants.some(({ call }) => call)
        ? `A list of calls separated by commas, as \`${path} = name(value), name(value)\`. They are numbered from 1, and the \
fields below are those of the first.`
        : `A list of records numbered from 1. The fields below are those of the first. A record may also stand on one \
line, as \`${path}.1 = { ... }\`.`,
      map: `Parts under names of your own, for which \`name\` stands below. A part may also stand on one line, as \
\`${path}.name = { ... }\`.`,
    }[container],
  ];

  if (paths.length > NAMED_PATHS) {
    texts.push("The same fields are written under every other field that links here.");
  } else if (paths.length > 1) {
    texts.push(`The same fields are written under ${joinWords(paths)}.`);
  }

  return texts
    .filter(Boolean)
    .map((text) => `\n${text}\n`)
    .join("");
}

/**
 * Creates the entry of a field.
 *
 * @param field - Field of a part.
 * @param owner - Path that the field is written under.
 * @param idOwner - Address that the field's own starts with.
 * @param listed - Address of the entry that lists some words, by those words.
 */
function createEntry(field: TGameField, owner: string, idOwner: string, listed: Map<string, string>): IReferenceEntry {
  const id: string = joinPath(idOwner, field.name);
  const words: IGameValue["words"] = getValue(field)?.words ?? [];
  const key: string = JSON.stringify(words);
  const earlier: string | undefined = listed.get(key);

  if (words.length && earlier === undefined) {
    listed.set(key, id);
  }

  return {
    name: joinPath(owner, field.name),
    id,
    isRequired: field.required,
    default: describeAbsence(field),
    takes: describeShape(field, earlier),
    isListed: earlier === undefined && field.shape === "value" && isWord(field.value),
    about: formatProse(field.about),
    words: earlier === undefined ? words : [],
  };
}

/**
 * Describes what a field takes, with links to parts and to the kinds it refers to.
 *
 * @param field - Field of a part.
 * @param earlier - Address of the entry that already lists the field's words.
 */
function describeShape(field: TGameField, earlier: string | undefined): string {
  switch (field.shape) {
    case "value":
      return describeValue(field.value, earlier);

    case "list":
      return `list of: ${describeValue(field.value, earlier)}`;

    case "named_values":
      return `under names of your own: ${describeValue(field.value, earlier)}`;

    case "reference_values":
      return `under names of ${formatLink(field.kind, `./${field.kind}.md`)}: ${describeValue(field.value, earlier)}`;

    case "part":
      return `[fields](#${getSectionId(field.part)})`;

    case "records":
      return `[records](#${getSectionId(field.part)})`;

    case "map":
      return `[named parts](#${getSectionId(field.part)})`;
  }
}

function describeValue(value: IGameValue, earlier: string | undefined): string {
  if (value.reference) {
    return `name of ${formatLink(value.reference, `./${value.reference}.md`)}`;
  }

  if (!isWord(value)) {
    return `${describeDefinitionValue(value)}${earlier ? `, as in ${formatLink(earlier, `#${earlier}`)}` : ""}`;
  }

  if (earlier) {
    return `a word of ${formatLink(earlier, `#${earlier}`)}`;
  }

  return value.words.length <= NAMED_WORDS ? formatWords(value.words.map(({ name }) => name)) : "a word of its list";
}

/**
 * Returns the address of the section that holds the fields of a part.
 */
function getSectionId(path: string): string {
  return `${path}-fields`;
}

/**
 * Describes leaving a field out, or returns nothing for a required one.
 */
function describeAbsence(field: TGameField): string | null {
  if (field.default !== null) {
    return `\`${field.default}\``;
  }

  if (field.required) {
    return null;
  }

  return field.shape === "part" && !field.optional ? "its defaults" : "none";
}
