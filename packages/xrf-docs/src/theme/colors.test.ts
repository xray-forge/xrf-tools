import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "@jest/globals";
import { ACCENT, type ColorScheme, DIVIDER, SURFACE, TEXT } from "@xrf/ui/theme";

const SELECTORS: Record<ColorScheme, string> = { light: ":root", dark: ".dark" };

const TOKENS: Record<string, Record<ColorScheme, string>> = {
  "--vp-c-bg": SURFACE.content,
  "--vp-c-bg-alt": SURFACE.frame,
  "--vp-c-bg-elv": SURFACE.overlay,
  "--vp-c-bg-soft": SURFACE.frame,
  "--vp-c-border": DIVIDER,
  "--vp-c-divider": DIVIDER,
  "--vp-c-gutter": DIVIDER,
  "--vp-c-text-1": TEXT.primary,
  "--vp-c-text-2": TEXT.secondary,
  "--vp-c-brand-1": ACCENT.primary.main,
  "--vp-c-brand-3": ACCENT.primary.main,
  "--vp-button-brand-text": ACCENT.primary.contrastText,
};

function readVariables(selector: string): Record<string, string> {
  const stylesheet: string = readFileSync(join(__dirname, "colors.css"), "utf8");
  const start: number = stylesheet.indexOf(`${selector} {`);
  const block: string = stylesheet.slice(start, stylesheet.indexOf("}", start));

  return Object.fromEntries([...block.matchAll(/(--[\w-]+): ([^;]+);/g)].map(([, name, value]) => [name, value]));
}

describe("colors.css", () => {
  it.each(["light", "dark"] as const)("states the editor's %s colours", (scheme) => {
    const expected: Record<string, string> = Object.fromEntries(
      Object.entries(TOKENS).map(([name, token]) => [name, token[scheme]])
    );

    expect(readVariables(SELECTORS[scheme])).toEqual(expected);
  });
});

describe("the brand mark", () => {
  it("is the editor's", () => {
    const file: string = "brand/xrf-mark-disc.svg";

    expect(readFileSync(join(__dirname, "../../pages/public", file), "utf8")).toBe(
      readFileSync(join(__dirname, "../../../xrf-editor-ui/public", file), "utf8")
    );
  });
});
