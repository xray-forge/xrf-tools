import { describeSchema, type IJsonSchema } from "#/reference/json-schema";
import type { IReferenceEntry } from "#/reference/reference-entry";
import { formatProse } from "#/reference/reference-text";

/**
 * Creates the entries of a command's or a read's arguments, required ones first, addressed after their owner.
 *
 * @param input - Schema of all the arguments.
 * @param owner - Address of the command or the read.
 */
export function createSchemaEntries(input: IJsonSchema, owner: string): Array<IReferenceEntry> {
  const required: Array<string> = input.required ?? [];

  return Object.entries(input.properties ?? {})
    .sort(([first], [second]) => Number(required.includes(second)) - Number(required.includes(first)))
    .map(([name, schema]) => ({
      name,
      id: `${owner}.${name}`,
      isRequired: required.includes(name),
      takes: describeSchema(schema),
      about: formatProse(schema.description ?? ""),
    }));
}
