import { describe, expect, it } from "@jest/globals";

import { type IReferenceEntry, writeEntries, writeEntry, writeEntryIndex } from "#/reference/reference-entry";

describe("writeEntry", () => {
  it("states what an entry takes above its text and the meanings of its words", () => {
    expect(
      writeEntry(
        {
          name: "--mode <mode>",
          id: "mode",
          default: "`walk`",
          takes: "`walk`, `fly`",
          about: "How it moves.",
          words: [{ name: "walk", about: "on foot" }, { name: "fly" }, { name: "run", about: "on foot" }],
        },
        3
      )
    ).toBe(`
### \`--mode <mode>\` {#mode}

Default: \`walk\`. Takes: \`walk\`, \`fly\`.

How it moves.

Values:

- \`walk\`, \`run\`: On foot.
- \`fly\`
`);
  });

  it("leaves out what is not known", () => {
    expect(writeEntry({ name: "seed", id: "seed" }, 2)).toBe("\n## `seed` {#seed}\n");
    expect(writeEntry({ name: "seed", id: "seed", isRequired: true, takes: "`a`", isListed: true }, 2)).toBe(
      "\n## `seed` {#seed}\n\nRequired.\n"
    );
  });
});

describe("writeEntries", () => {
  it("writes a heading only above entries", () => {
    expect(writeEntries("Options", [], 2)).toBe("");
    expect(writeEntries("Options", [{ name: "a", id: "a" }], 2)).toBe("\n## Options\n\n### `a` {#a}\n");
  });
});

describe("writeEntryIndex", () => {
  const entries: Array<IReferenceEntry> = Array.from({ length: 8 }, (_, index) => ({
    name: `a${index}`,
    id: `a${index}`,
    isRequired: index === 0,
    default: "`1`",
    takes: "`x|y`",
  }));

  it("links each entry of a page long enough to need it", () => {
    const index: string = writeEntryIndex("Setting", entries);

    expect(index).toContain("\n| Setting | Default | Takes |\n| --- | --- | --- |\n");
    expect(index).toContain("\n| [`a0`](#a0) | required | `x\\|y` |\n| [`a1`](#a1) | `1` | `x\\|y` |\n");
    expect(writeEntryIndex("Setting", entries.slice(1))).toBe("");
  });
});
