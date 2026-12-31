import type { IGameDefinitionKind, IGameDefinitionPart, IGameValue } from "#/reference/game/game-description";
import { describeBounds, describeSchema, type IJsonSchema } from "#/reference/json-schema";

/**
 * Returns the part that a name, its first path, names.
 */
export function findPart({ parts }: IGameDefinitionKind, name: string): IGameDefinitionPart | undefined {
  return parts.find((part) => part.paths[0] === name);
}

/**
 * Returns whether a value is one of its words and nothing else.
 */
export function isWord({ schema }: IGameValue): boolean {
  return schema.enum !== undefined;
}

/**
 * Returns whether a value is one of its words or a name that other definitions make.
 */
export function isWordOrName({ schema, words }: IGameValue): boolean {
  return schema.type === "string" && !schema.enum && words.length > 0;
}

/**
 * Joins the path of a part, empty for the definition itself, with the name of a field in it.
 */
export function joinPath(owner: string, name: string): string {
  return owner ? `${owner}.${name}` : name;
}

/**
 * Describes a value as a file writes it: `number from 0 to 1, in metres`.
 */
export function describeDefinitionValue(value: IGameValue): string {
  if (value.reference) {
    return `name of ${value.reference}`;
  }

  if (isWord(value)) {
    return "one word";
  }

  if (isWordOrName(value)) {
    return "one word, or a name that other definitions make";
  }

  const schema: IJsonSchema = value.schema.anyOf?.[0] ?? value.schema;
  const isVector: boolean = schema.items?.type === "number";
  const bounds: string = schema.items ? describeBounds(schema.items) : "";

  return [
    isVector ? `three numbers split by commas${bounds && `, each${bounds}`}` : describeSchema(schema),
    ...(value.unit ? [`in ${value.unit}`] : []),
    ...value.words.map((word) => `or ${word.name}`),
  ].join(", ");
}
