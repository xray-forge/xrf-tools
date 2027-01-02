import { formatWords } from "#/reference/reference-text";

/**
 * Part of JSON Schema that the programs' descriptions use.
 */
export interface IJsonSchema {
  type?: string;
  description?: string;
  format?: string;
  enum?: Array<string>;
  anyOf?: Array<IJsonSchema>;
  properties?: Record<string, IJsonSchema>;
  required?: Array<string>;
  items?: IJsonSchema;
  minItems?: number;
  maxItems?: number;
  minimum?: number;
  maximum?: number;
  exclusiveMinimum?: number;
  exclusiveMaximum?: number;
}

/**
 * Descriptions of the texts that the game reads in a format of its own.
 */
const FORMATS: Record<string, string> = {
  condition: "condition",
  entity: "entity: actor, a field of the event waited for, such as subject, or a fact that holds one",
};

/**
 * Describes in words the values that a schema takes: its alternatives, its choices, or its type with its bounds.
 */
export function describeSchema(schema: IJsonSchema): string {
  if (schema.anyOf) {
    return schema.anyOf.map(describeSchema).join(", or ");
  }

  if (schema.enum) {
    return formatWords(schema.enum);
  }

  switch (schema.type) {
    case undefined:
      return "any value";

    case "boolean":
      return "true or false";

    case "integer":
      return `whole number${describeBounds(schema)}`;

    case "number":
      return `number${describeBounds(schema)}`;

    case "string":
      return FORMATS[schema.format ?? ""] ?? "text";

    case "array":
      return describeList(schema);

    default:
      return schema.type;
  }
}

function describeList({ items, maxItems, minItems }: IJsonSchema): string {
  const length: string = describeLength(minItems, maxItems);

  return items ? `${length}, each a ${describeSchema(items)}` : length;
}

function describeLength(least?: number, most?: number): string {
  if (most === undefined) {
    return "a list of values";
  }

  if (least === undefined) {
    return `up to ${most} values`;
  }

  return least === most ? `${least} values` : `${least} to ${most} values`;
}

/**
 * Describes the bounds of a number, to follow its type: ` from 0 to 1`, or nothing without bounds.
 */
export function describeBounds(schema: IJsonSchema): string {
  const least: string = formatBound(" from ", schema.minimum) || formatBound(" above ", schema.exclusiveMinimum);
  const most: string = formatBound(" to ", schema.maximum) || formatBound(" below ", schema.exclusiveMaximum);

  return !least && most.startsWith(" to") ? ` up${most}` : `${least}${most}`;
}

/**
 * Formats a bound, or nothing for one that is there only because JSON holds no larger number exactly.
 */
function formatBound(words: string, bound?: number): string {
  return bound !== undefined && Math.abs(bound) < Number.MAX_SAFE_INTEGER ? `${words}${bound}` : "";
}
