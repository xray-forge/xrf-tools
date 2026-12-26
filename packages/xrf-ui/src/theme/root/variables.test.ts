import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "@jest/globals";

import { Theme } from "#/theme/styles";

import { createApplicationTheme } from "./creation";
import { getSchemeVariables, getThemeVariables } from "./variables";

const CONSUMERS: ReadonlyArray<string> = ["./tailwind.css", "./base.css", "./syntax.css"];

function readPublished(): Array<string> {
  const theme: Theme = createApplicationTheme();

  return [
    ...Object.keys(getThemeVariables(theme)),
    ...Object.keys(getSchemeVariables("dark")),
    ...Object.keys(getSchemeVariables("light")),
  ];
}

function readConsumed(): Array<string> {
  const reference: RegExp = /var\((--xrf-[a-z0-9-]+)\)/g;

  return CONSUMERS.flatMap((it: string) => {
    const text: string = readFileSync(resolve(__dirname, it), "utf8");

    return [...text.matchAll(reference)].map(([, name]: RegExpMatchArray) => name);
  });
}

describe("theme variables", () => {
  it("publishes every property the stylesheets read", () => {
    const published: Set<string> = new Set(readPublished());

    // A name read but never published resolves to nothing, without a build failure.
    for (const name of new Set(readConsumed())) {
      expect({ name, isPublished: published.has(name) }).toEqual({ name, isPublished: true });
    }
  });

  it("publishes nothing the stylesheets do not read", () => {
    const consumed: Set<string> = new Set(readConsumed());

    for (const name of new Set(readPublished())) {
      expect({ name, isRead: consumed.has(name) }).toEqual({ name, isRead: true });
    }
  });

  it("states every scheme-dependent property in both schemes", () => {
    expect(Object.keys(getSchemeVariables("light"))).toEqual(Object.keys(getSchemeVariables("dark")));

    for (const [name, value] of Object.entries(getSchemeVariables("light"))) {
      // Equal values mean the token was stated for one scheme only.
      expect({
        name,
        differs: value !== getSchemeVariables("dark")[name as keyof ReturnType<typeof getSchemeVariables>],
      }).toEqual({ name, differs: true });
    }
  });
});
