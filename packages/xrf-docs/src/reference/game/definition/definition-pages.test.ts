import { describe, expect, it } from "@jest/globals";

import { createDefinitionPages } from "#/reference/game/definition/definition-pages";
import { writeDefinitionTemplate } from "#/reference/game/definition/definition-template";
import { describeDefinitionValue } from "#/reference/game/definition/definition-text";
import type { IGameDefinitionKind, IGameValue, TGameField, TGameFieldShape } from "#/reference/game/game-description";
import type { IJsonSchema } from "#/reference/json-schema";

function createValue(schema: IJsonSchema, value: Partial<IGameValue> = {}): IGameValue {
  return { schema, unit: null, reference: null, words: [], ...value };
}

function createField(name: string, about: string, shape: TGameFieldShape, field: Partial<TGameField> = {}): TGameField {
  return { name, about, default: null, required: false, ...shape, ...field } as TGameField;
}

const WEAPON: IGameDefinitionKind = {
  name: "weapon",
  parts: [
    {
      paths: [""],
      container: "single",
      about: "A firearm.",
      fields: [
        createField("fire", "How it fires.", { shape: "part", part: "fire", optional: false }, { required: true }),
        createField("sway", "How steady it is; without one it never sways.", {
          shape: "part",
          part: "sway",
          optional: true,
        }),
        createField(
          "hud_scale",
          "Its size in the hands.",
          { shape: "value", value: createValue({ type: "number", exclusiveMinimum: 0, maximum: 2 }) },
          { default: "1.0" }
        ),
        createField("on_hit", "The effect of its hits.", {
          shape: "value",
          value: createValue({ type: "string" }, { reference: "effect" }),
        }),
        createField("chances", "How often a hit gives each effect.", {
          shape: "reference_values",
          kind: "effect",
          value: createValue({ type: "number", minimum: 0, maximum: 1 }),
        }),
      ],
      variants: null,
    },
    {
      paths: ["fire"],
      container: "single",
      about: "How a firearm fires.",
      fields: [
        createField(
          "rate",
          "How fast it fires.",
          {
            shape: "value",
            value: createValue({ type: "number", exclusiveMinimum: 0, maximum: 6000 }, { unit: "rounds a minute" }),
          },
          { required: true }
        ),
        createField("modes", "The modes it switches between, in order.", {
          shape: "list",
          value: createValue(
            { type: "string", enum: ["single", "automatic"] },
            {
              words: [
                { name: "single", about: "One." },
                { name: "automatic", about: "As many as it is held for." },
              ],
            }
          ),
        }),
      ],
      variants: null,
    },
    {
      paths: ["sway"],
      container: "single",
      about: "How a firearm sways.",
      fields: [
        createField(
          "amplitude",
          "How far.",
          { shape: "value", value: createValue({ type: "number", minimum: 0, maximum: 0.1 }) },
          { required: true }
        ),
      ],
      variants: null,
    },
  ],
};

const EFFECT: IGameDefinitionKind = {
  name: "effect",
  parts: [
    {
      paths: [""],
      container: "single",
      about: "An effect.",
      fields: [
        createField("first", "What it changes at once.", { shape: "part", part: "first", optional: true }),
        createField("changes", "What it changes later, in order.", { shape: "records", part: "first" }),
      ],
      variants: null,
    },
    {
      paths: ["first", "changes"],
      container: "single",
      about: "One change of an effect.",
      fields: [
        createField(
          "attribute",
          "The attribute changed.",
          { shape: "value", value: createValue({ type: "string" }) },
          { required: true }
        ),
        createField("place", "Where it is felt.", {
          shape: "value",
          value: createValue({
            type: "array",
            minItems: 3,
            maxItems: 3,
            items: { type: "number", minimum: -1, maximum: 1 },
          }),
        }),
      ],
      variants: {
        field: "attribute",
        variants: [
          {
            name: "health",
            call: null,
            fields: [createField("amount", "How much.", { shape: "value", value: createValue({ type: "number" }) })],
          },
          {
            name: "bleed",
            call: "bleed(rate)",
            fields: [createField("rate", "How fast.", { shape: "value", value: createValue({ type: "number" }) })],
          },
        ],
      },
    },
  ],
};

describe("createDefinitionPages", () => {
  const [index, effect, weapon] = createDefinitionPages([EFFECT, WEAPON]).map(({ content }) => content);

  it("links every kind to its page", () => {
    expect(index).toContain("| [`effect`](./effect.md) | An effect |\n| [`weapon`](./weapon.md) | A firearm |\n");
  });

  it("says of each field what it takes and what leaving it out means", () => {
    for (const text of [
      "### `fire` {#fire}\n\nRequired. Takes: [fields](#fire-fields).\n\nHow it fires.\n",
      "### `sway` {#sway}\n\nDefault: none. Takes: [fields](#sway-fields).\n",
      "### `hud_scale` {#hud_scale}\n\nDefault: `1.0`. Takes: number above 0 to 2.\n",
      "### `on_hit` {#on_hit}\n\nDefault: none. Takes: name of [`effect`](./effect.md).\n",
      "### `chances` {#chances}\n\nDefault: none. Takes: under names of [`effect`](./effect.md): number from 0 to 1.\n",
      "### `fire.rate` {#fire.rate}\n\nRequired. Takes: number above 0 to 6000, in rounds a minute.\n",
      "### `fire.modes` {#fire.modes}\n\nDefault: none. Takes: list of: `single`, `automatic`.\n",
      "\nValues:\n\n- `single`: One.\n- `automatic`: As many as it is held for.\n",
    ]) {
      expect(weapon).toContain(text);
    }
  });

  it("writes the fields of a shared part once, with every path that holds them", () => {
    for (const text of [
      "### `first` {#first}\n\nDefault: none. Takes: [fields](#first-fields).\n",
      "### `changes` {#changes}\n\nDefault: none. Takes: [records](#first-fields).\n",
      "## Fields of `first` {#first-fields}\n\nOne change of an effect.\n",
      "\nThe same fields are written under `first` and `changes`.\n",
      "### `first.place` {#first.place}\n\nDefault: none. Takes: three numbers split by commas, each from -1 to 1.\n",
      "### `attribute = health` {#first.health}\n\nFields beside `first.attribute = health`.\n",
      "#### `first.amount` {#first.health.amount}\n",
      "### `bleed` {#first.bleed}\n\nWritten `first = bleed(rate)`. A patch changes one of its values by its path.\n",
    ]) {
      expect(effect).toContain(text);
    }
  });
});

describe("describeDefinitionValue", () => {
  it("tells words that definitions add to from a closed list of them", () => {
    const words = [{ name: "health", about: "Health." }];

    expect(describeDefinitionValue(createValue({ type: "string", enum: ["health"] }, { words }))).toBe("one word");
    expect(describeDefinitionValue(createValue({ type: "string" }, { words }))).toBe(
      "one word, or a name that other definitions make"
    );
    expect(describeDefinitionValue(createValue({ type: "string" }))).toBe("text");
  });

  it("tells a list of names from a position", () => {
    expect(describeDefinitionValue(createValue({ type: "array", items: { type: "number" } }))).toBe(
      "three numbers split by commas"
    );
    expect(describeDefinitionValue(createValue({ type: "array", items: { type: "string" } }))).toBe(
      "a list of values, each a text"
    );
  });
});

describe("writeDefinitionTemplate", () => {
  it("leaves empty what is required and comments the rest at its default", () => {
    expect(writeDefinitionTemplate(WEAPON)).toBe(`; A firearm.

[weapon.my_weapon]

; --- fire: How it fires.

; How fast it fires.
; Takes number above 0 to 6000, in rounds a minute. Required.
fire.rate =

; The modes it switches between, in order.
; Takes one word; several are split by commas.
; Words: single, automatic.
; fire.modes =

; --- sway: How steady it is; without one it never sways.

; How far.
; Takes number from 0 to 0.1. Required where sway is written.
; sway.amplitude =

; Its size in the hands.
; Takes number above 0 to 2.
; hud_scale = 1.0

; The effect of its hits.
; Takes name of effect.
; on_hit =

; How often a hit gives each effect.
; Takes number from 0 to 1; each stands under the name of a definition.
; chances.my_effect =`);
  });

  it("refers to a part already written, and lists only its required fields", () => {
    const template: string = writeDefinitionTemplate(EFFECT);

    expect(template).toContain(
      "\n; --- Beside first.attribute = health:\n\n; How much.\n; Takes number.\n; first.amount ="
    );
    expect(template).toContain(
      "\n; Its fields are those of first, written changes.1.<field>.\n; changes.1.attribute ="
    );
    expect(template).not.toContain("changes.1.place");
  });
});
