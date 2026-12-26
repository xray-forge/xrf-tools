import { describe, expect, it } from "@jest/globals";
import { ESyntaxToken, ISyntaxSpan } from "@xrf/syntax";

import { toLexicalLine } from "@/tools/configs-explorer/lib/lexical";

function textOf(spans: Array<ISyntaxSpan>, token: ESyntaxToken): Array<string> {
  return spans.filter((span: ISyntaxSpan) => span.token === token).map((span: ISyntaxSpan) => span.text);
}

function lex(line: string): Array<ISyntaxSpan> {
  return toLexicalLine(line);
}

describe("toLexicalLine", () => {
  it("reproduces the line it colours", () => {
    for (const line of ["[wpn_ak74]", "cost = 1000", "; end"]) {
      expect(
        lex(line)
          .map((span: ISyntaxSpan) => span.text)
          .join("")
      ).toBe(line);
    }
  });

  it("colours nothing on an empty line and leaves a whitespace-only one plain", () => {
    expect(lex("")).toEqual([]);
    // The Authored view never has this case, since the parser empties whitespace-only lines.
    expect(lex("   ")).toEqual([{ token: ESyntaxToken.PLAIN, text: "   " }]);
  });

  it("keeps the inner spaces of a section name, which the engine counts as part of it", () => {
    // The parser does not trim section names, so these are two different sections.
    expect(lex("[  wpn_base  ]")).toEqual([{ token: ESyntaxToken.SECTION, text: "[  wpn_base  ]" }]);
    expect(lex("[wpn_base]")).toEqual([{ token: ESyntaxToken.SECTION, text: "[wpn_base]" }]);
  });

  it("colours a header apart from the parents it inherits", () => {
    const spans: Array<ISyntaxSpan> = lex("[wpn_ak74]:wpn_base,identity_immunities");

    expect(textOf(spans, ESyntaxToken.SECTION)).toEqual(["[wpn_ak74]"]);
    expect(textOf(spans, ESyntaxToken.TYPE)).toEqual(["wpn_base,identity_immunities"]);
  });

  it("colours an include and the quoted path it names", () => {
    const spans: Array<ISyntaxSpan> = lex('#include "items\\w_*.ltx"');

    expect(textOf(spans, ESyntaxToken.DIRECTIVE)).toEqual(["#include"]);
    expect(textOf(spans, ESyntaxToken.STRING)).toEqual(['"items\\w_*.ltx"']);
  });

  it("does not recognise a DLTX operation prefix on a header", () => {
    // A header rule matches only at the line start, so a prefix leaves the line plain. The backend's structure
    // describes headers and replaces these spans.
    expect(lex("![wpn_ak74]")).toEqual([{ token: ESyntaxToken.PLAIN, text: "![wpn_ak74]" }]);
    expect(lex("@[s]")).toEqual([{ token: ESyntaxToken.PLAIN, text: "@[s]" }]);
    expect(lex("!![s]")).toEqual([{ token: ESyntaxToken.PLAIN, text: "!![s]" }]);
  });

  it("does not recognise a DLTX operation prefix on a key", () => {
    // The structure does not cover keys, so a patched key stays plain with its `=` marked.
    expect(lex(">key = a")).toEqual([
      { token: ESyntaxToken.PLAIN, text: ">key " },
      { token: ESyntaxToken.OPERATOR, text: "=" },
      { token: ESyntaxToken.PLAIN, text: " a" },
    ]);
    expect(textOf(lex("<key = b"), ESyntaxToken.KEY)).toEqual([]);
    // A key is recognised only before a `=`, which a removal does not have.
    expect(lex("!key")).toEqual([{ token: ESyntaxToken.PLAIN, text: "!key" }]);
  });

  it("ends a value at the semicolon that opens a comment", () => {
    const spans: Array<ISyntaxSpan> = lex("cost = 1000 ;in rubles");

    expect(textOf(spans, ESyntaxToken.KEY)).toEqual(["cost"]);
    expect(textOf(spans, ESyntaxToken.NUMBER)).toEqual(["1000"]);
    expect(textOf(spans, ESyntaxToken.COMMENT)).toEqual([";in rubles"]);
  });

  it("keeps a semicolon inside a quoted value out of the comment", () => {
    const spans: Array<ISyntaxSpan> = lex('path = "a;b"');

    expect(textOf(spans, ESyntaxToken.STRING)).toEqual(['"a;b"']);
    expect(textOf(spans, ESyntaxToken.COMMENT)).toEqual([]);
  });

  it("colours a double slash as a comment, which the parser does not agree with", () => {
    // The parser cuts a value at `//` only when it is the line's first slash: it keeps `// c` in `a/b // c`, which this
    // rule still colours as a comment.
    expect(textOf(lex("cost = 1000 // in rubles"), ESyntaxToken.COMMENT)).toEqual(["// in rubles"]);
  });

  it("does not read a key out of a comment line", () => {
    const spans: Array<ISyntaxSpan> = lex("; disabled = 1");

    expect(textOf(spans, ESyntaxToken.COMMENT)).toEqual(["; disabled = 1"]);
    expect(textOf(spans, ESyntaxToken.KEY)).toEqual([]);
  });

  it("colours a scheme binding like any other key", () => {
    expect(textOf(lex("$scheme = weapon"), ESyntaxToken.KEY)).toEqual(["$scheme"]);
  });
});
