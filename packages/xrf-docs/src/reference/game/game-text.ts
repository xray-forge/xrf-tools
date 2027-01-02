import type { IGameValue, TGameAvailability, TGameField } from "#/reference/game/game-description";
import { describeSchema } from "#/reference/json-schema";
import { formatProse } from "#/reference/reference-text";

/**
 * Formats a help text, with a note when only development runs have what it describes.
 */
export function formatAbout(help: string, availability: TGameAvailability): string {
  return `${formatProse(help)}${availability === "development" ? "\n\nDevelopment runs only." : ""}`;
}

/**
 * Returns the value a field holds, or each of its values. A field that holds parts has none.
 */
export function getValue(field: TGameField): IGameValue | undefined {
  return "value" in field ? field.value : undefined;
}

/**
 * Describes the values that a script's parameter or result takes, with a link to the kind it names.
 */
export function describeScriptValue({ reference, schema, unit }: IGameValue): string {
  const text: string = reference
    ? `name of [\`${reference}\`](../game/definitions/${reference}.md)`
    : describeSchema(schema);

  return unit ? `${text}, in ${unit}` : text;
}
