import { describe, expect, it } from "@jest/globals";

import { describeSchema, type IJsonSchema } from "#/reference/json-schema";

describe("describeSchema", () => {
  it.each<[string, IJsonSchema]>([
    ["any value", {}],
    ["text", { type: "string" }],
    ["condition", { type: "string", format: "condition" }],
    ["true or false", { type: "boolean" }],
    ["`a`, `b`", { type: "string", enum: ["a", "b"] }],
    ["whole number from 1 to 8", { type: "integer", minimum: 1, maximum: 8 }],
    ["number above 0", { type: "number", exclusiveMinimum: 0, maximum: Number.MAX_SAFE_INTEGER }],
    ["number up to 2", { type: "number", maximum: 2 }],
    ["number, or `none`", { anyOf: [{ type: "number" }, { enum: ["none"] }] }],
    ["3 values, each a number", { type: "array", minItems: 3, maxItems: 3, items: { type: "number" } }],
    ["1 to 3 values", { type: "array", minItems: 1, maxItems: 3 }],
    ["up to 3 values", { type: "array", maxItems: 3 }],
    ["a list of values", { type: "array" }],
  ])("says %s", (words, schema) => {
    expect(describeSchema(schema)).toBe(words);
  });
});
