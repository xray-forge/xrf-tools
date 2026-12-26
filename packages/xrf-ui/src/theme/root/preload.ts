import { toColorSchemeSelector } from "#/theme";
import { Theme } from "#/theme/styles";

import { createApplicationTheme } from "./creation";
import { getSchemeVariables, getThemeVariables } from "./variables";

/**
 * Serializes one of MUI's generated style objects, a tree of rules keyed by selector, to CSS text.
 */
function toCssRules(rule: Record<string, unknown>, selector?: string): string {
  const declarations: Array<string> = [];
  const nested: Array<string> = [];

  for (const [key, value] of Object.entries(rule)) {
    if (value !== null && typeof value === "object") {
      nested.push(toCssRules(value as Record<string, unknown>, key));
    } else if (value !== undefined) {
      declarations.push(`${key}: ${String(value)};`);
    }
  }

  const body: string = declarations.length > 0 ? `${selector ?? ":root"} { ${declarations.join(" ")} }` : "";

  return [body, ...nested].filter(Boolean).join("\n");
}

/**
 * Formats custom properties as CSS declarations.
 */
function toDeclarations(variables: Record<string, string>): string {
  return Object.entries(variables)
    .map(([name, value]) => `${name}: ${value};`)
    .join("\n      ");
}

/**
 * Returns the theme's CSS for the page's head, so the first paint does not wait for React or MUI.
 *
 * It holds MUI's palette sheets, the design tokens of `getThemeVariables`, and the paints of `getSchemeVariables` for
 * each colour scheme.
 */
export function getPreloadThemeCss(): string {
  const theme: Theme = createApplicationTheme();
  const sheets: Array<Record<string, unknown>> = theme.generateStyleSheets();

  return [
    ...sheets.map((sheet: Record<string, unknown>) => toCssRules(sheet)),
    `html {
      ${toDeclarations(getThemeVariables(theme))}
      ${toDeclarations(getSchemeVariables("dark"))}
      color-scheme: dark;
    }`,
    `html${toColorSchemeSelector("light")} {
      ${toDeclarations(getSchemeVariables("light"))}
      color-scheme: light;
    }`,
  ].join("\n");
}
