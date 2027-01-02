import type {
  IGameScript,
  IGameScriptEvent,
  IGameScriptFunction,
  IGameScriptObjectType,
  TGameField,
} from "#/reference/game/game-description";
import { describeScriptValue, getValue } from "#/reference/game/game-text";
import { type IReferenceEntry, writeEntries, writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import { formatLink, formatProse } from "#/reference/reference-text";

const KINDS: Record<IGameScriptFunction["kind"], string> = {
  condition: "Condition",
  value: "Value",
  action: "Action",
};

/**
 * Words before what each value of a parameter takes.
 */
const SEVERAL: Partial<Record<TGameField["shape"], string>> = {
  list: "list of: ",
  named_values: "under names: ",
  reference_values: "under names of definitions: ",
};

/**
 * Creates the pages on scripting, each completing one written by hand.
 */
export function createScriptingPages({ api_version: version, simulation }: IGameScript): Array<IReferencePage> {
  const { constants, events, functions, object_types: types } = simulation;

  return [
    {
      path: "scripting/functions",
      content: `Version of the functions and events: \`${version}\`.\n${functions.map(writeFunction).join("")}`,
    },
    { path: "scripting/events", content: events.map(writeEvent).join("") },
    {
      path: "scripting/objects",
      content: [
        writeEntries(
          "Types",
          types.map((type) => createTypeEntry(type, simulation)),
          2
        ),
        writeEntries(
          "Constants",
          constants.map(({ about, name, type }) => ({
            name,
            id: name,
            note: `Always ${formatType(type)}.`,
            about: formatProse(about),
          })),
          2
        ),
      ].join(""),
    },
  ];
}

/**
 * Describes a type with what is for its own objects. What its parent has is listed there.
 */
function createTypeEntry(
  { about, name, parent }: IGameScriptObjectType,
  { events, functions }: IGameScript["simulation"]
): IReferenceEntry {
  const called: Array<string> = functions
    .filter(({ subject }) => subject?.type === name)
    .map((callee) => formatLink(callee.name, `./functions.md#${callee.name}`));
  const told: Array<string> = events
    .filter(({ fields }) => fields.some((field) => field.object_type === name))
    .map((event) => formatLink(event.name, `./events.md#${event.name}`));

  return {
    name,
    id: name,
    note: parent ? `A kind of ${formatType(parent)}, with all that it has.` : "",
    about: [
      formatProse(about),
      called.length ? `Functions: ${called.join(", ")}.` : "",
      told.length ? `Events that tell of one: ${told.join(", ")}.` : "",
    ]
      .filter(Boolean)
      .join("\n\n"),
  };
}

function writeEvent({ about, fields, has_before_stage: hasBeforeStage, name }: IGameScriptEvent): string {
  const list: string = fields
    .map(({ is_optional: isOptional, name: field, object_type: objectType, type }) => {
      const held: string = objectType ? formatType(objectType) : `\`${type}\``;

      return `- \`${field}\`: ${held}${isOptional ? ", or nothing" : ""}\n`;
    })
    .join("");

  return writeEntry(
    {
      name,
      id: name,
      note: hasBeforeStage ? "A handler may also change or refuse it before it happens." : "",
      about: `${formatProse(about)}\n\nFields:\n\n${list}`.trimEnd(),
    },
    2
  );
}

function writeFunction({ about, kind, name, parameters, result, subject }: IGameScriptFunction): string {
  const note: Array<string> = [
    `${KINDS[kind]} ${describeSubject(subject)}.`,
    result ? `Returns: ${describeScriptValue(result.value)}${result.is_optional ? ", or nothing" : ""}.` : "",
  ];

  return [
    writeEntry({ name, id: name, note: note.filter(Boolean).join(" "), about: formatProse(about) }, 2),
    ...parameters.map((parameter) => writeEntry(createParameterEntry(parameter, name), 3)),
  ].join("");
}

function describeSubject(subject: IGameScriptFunction["subject"]): string {
  if (!subject) {
    return "on the world";
  }

  return subject.is_optional
    ? `on the world, or on a ${formatType(subject.type)} given as its first argument`
    : `on a ${formatType(subject.type)}, its first argument`;
}

function formatType(name: string): string {
  return formatLink(name, `./objects.md#${name}`);
}

function createParameterEntry(parameter: TGameField, owner: string): IReferenceEntry {
  const value = getValue(parameter);

  return {
    name: parameter.name,
    id: `${owner}.${parameter.name}`,
    isRequired: parameter.required,
    default: parameter.default && `\`${parameter.default}\``,
    takes: value && `${SEVERAL[parameter.shape] ?? ""}${describeScriptValue(value)}`,
    about: formatProse(parameter.about),
    words: value?.words,
  };
}
