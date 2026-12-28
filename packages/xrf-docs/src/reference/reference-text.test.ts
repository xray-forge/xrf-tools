import { describe, expect, it } from "@jest/globals";

import { formatProse, formatSummary, formatTable, joinWords, splitSummary } from "#/reference/reference-text";

describe("formatProse", () => {
  it.each([
    ["writes sentences", "a level's music tracks", "A level's music tracks."],
    ["keeps an end that a sentence already has", "Is it on?", "Is it on?"],
    ["keeps paragraphs apart", "first one\n\nsecond one", "First one.\n\nSecond one."],
    [
      "marks flags, paths and names",
      "see --dest, or a/b.txt and my_name.",
      "See `--dest`, or `a/b.txt` and `my_name`.",
    ],
    ["leaves a possessive outside the name", "as level.ini's own", "As `level.ini`'s own."],
    ["keeps what is already code", "write `<name>` or *", "Write `<name>` or `*`."],
    ["takes a quoted word as a value to type", "either 'none' or a name", "Either `none` or a name."],
    ["escapes brackets that name nothing", "health >= 3 and x < 5", "Health &gt;= 3 and x &lt; 5."],
    ["does not mark the start of a call of several arguments", "such as f(a, b_c)", "Such as f(a, `b_c`)."],
  ])("%s", (_, help, text) => {
    expect(formatProse(help)).toBe(text);
  });
});

describe("formatSummary", () => {
  it("takes the first sentence, without its full stop", () => {
    expect(formatSummary("reads it. Then writes it.")).toBe("Reads it");
    expect(formatSummary("Reads it\n\nThen writes it.")).toBe("Reads it");
  });
});

describe("splitSummary", () => {
  it("splits after the first sentence, and not inside a name", () => {
    expect(splitSummary("Reads level.ini first. Then the rest.")).toEqual(["Reads level.ini first.", "Then the rest."]);
    expect(splitSummary("Reads it all.")).toEqual(["Reads it all.", ""]);
  });
});

describe("formatTable", () => {
  it("escapes what would end a cell or a row", () => {
    expect(formatTable(["Name", "Takes"], [["`a|b`", "one\ntwo"]])).toBe(
      "| Name | Takes |\n| --- | --- |\n| `a\\|b` | one two |\n"
    );
  });
});

describe("joinWords", () => {
  it("joins words as a sentence does", () => {
    expect(joinWords(["a"])).toBe("`a`");
    expect(joinWords(["a", "b", "c"])).toBe("`a`, `b` and `c`");
  });
});
