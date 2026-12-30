import type { IGameScript, IGameScriptFunction, TGameField } from "#/reference/game/game-description";
import { describeScriptValue, getValue } from "#/reference/game/game-text";
import { type IReferenceEntry, writeEntry } from "#/reference/reference-entry";
import type { IReferencePage } from "#/reference/reference-page";
import { formatProse, formatWords } from "#/reference/reference-text";

const KINDS: Record<IGameScriptFunction["kind"], string> = {
  condition: "Condition",
  value: "Value",
  action: "Action",
};

const SUBJECTS: Record<IGameScriptFunction["subject"], string> = {
  none: "on the world",
  entity: "on an object, its first argument",
  optional_entity: "on the world, or on an object given as its first argument",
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
 * Creates the page of the functions that scripts and definitions call by name.
 */
export function createScriptPage({ api_version: version, simulation }: IGameScript): IReferencePage {
  const events: Array<string> = simulation.events.map(({ about, name, roles }) =>
    writeEntry({ name, id: `event-${name}`, about: `${formatProse(about)}\n\nRoles: ${formatWords(roles)}.` }, 3)
  );

  return {
    path: "script-functions",
    content: `# Script functions

Native functions that scripts and definitions call by name, version \`${version}\` of the API. Each runs in the game's \
tick, so what it changes is saved and replayed.

## Functions
${simulation.functions.map(writeFunction).join("")}
## Events

Events that the game itself tells. A rule or a transition waits for one by its name, as in \`when.event = death\`, and
names its entities by their roles. A definition of the kind [\`event\`](./definitions/event.md) declares more.
${events.join("")}`,
  };
}

function writeFunction({ about, kind, name, parameters, result, subject }: IGameScriptFunction): string {
  const returns: string = result ? ` Returns: ${describeScriptValue(result)}.` : "";

  return [
    writeEntry(
      { name, id: name, note: `${KINDS[kind]} ${SUBJECTS[subject]}.${returns}`, about: formatProse(about) },
      3
    ),
    ...parameters.map((parameter) => writeEntry(createParameterEntry(parameter, name), 4)),
  ].join("");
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
