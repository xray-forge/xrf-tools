import { Nullable } from "@xrf/types";

import { getSyntaxRules } from "#/syntax-rules";
import { ESyntaxLanguage, ESyntaxToken, ISyntaxRule, ISyntaxSpan } from "#/syntax.types";

const SCANNERS: Map<ESyntaxLanguage, Nullable<RegExp>> = new Map();

/**
 * Combines the rules of a language into one expression, so a file is scanned in one pass.
 *
 * @param rules - Ordered rules of one language.
 * @returns The expression, whose capture group N + 1 is rule N, or null when there are no rules.
 */
function buildScanner(rules: Array<ISyntaxRule>): Nullable<RegExp> {
  if (!rules.length) {
    return null;
  }

  return new RegExp(rules.map((rule: ISyntaxRule) => `(${rule.pattern})`).join("|"), "gm");
}

/**
 * Returns the scanner of a language, built on first use and cached.
 *
 * @param language - Language to scan.
 * @returns The expression, or null when the language has no rules.
 */
function getScanner(language: ESyntaxLanguage): Nullable<RegExp> {
  if (!SCANNERS.has(language)) {
    SCANNERS.set(language, buildScanner(getSyntaxRules(language)));
  }

  return SCANNERS.get(language) ?? null;
}

/**
 * Splits source text into coloured spans.
 *
 * The first rule that matches at a position wins, so comments and strings come before the operators and keywords they
 * can contain.
 *
 * @param content - Text to colour.
 * @param language - Grammar to colour it with.
 * @returns The spans in order; their joined text equals `content`.
 */
export function highlightSyntax(content: string, language: ESyntaxLanguage): Array<ISyntaxSpan> {
  const scanner: Nullable<RegExp> = getScanner(language);

  if (!content) {
    return [];
  }

  if (!scanner) {
    return [{ token: ESyntaxToken.PLAIN, text: content }];
  }

  const rules: Array<ISyntaxRule> = getSyntaxRules(language);
  const spans: Array<ISyntaxSpan> = [];

  let plainStart: number = 0;
  let match: Nullable<RegExpExecArray>;

  scanner.lastIndex = 0;

  while ((match = scanner.exec(content)) !== null) {
    // An empty match would keep the scan at one position forever.
    if (!match[0]) {
      scanner.lastIndex += 1;

      continue;
    }

    if (match.index > plainStart) {
      spans.push({ token: ESyntaxToken.PLAIN, text: content.slice(plainStart, match.index) });
    }

    spans.push({ token: rules[getMatchedRule(match)].token, text: match[0] });
    plainStart = match.index + match[0].length;
  }

  if (plainStart < content.length) {
    spans.push({ token: ESyntaxToken.PLAIN, text: content.slice(plainStart) });
  }

  return spans;
}

/**
 * Finds the rule that produced a match, by the capture group that filled.
 *
 * @param match - Match of a combined scanner.
 * @returns The index of the rule, or zero when no group filled.
 */
function getMatchedRule(match: RegExpExecArray): number {
  for (let group = 1; group < match.length; group += 1) {
    if (match[group] !== undefined) {
      return group - 1;
    }
  }

  return 0;
}
