import { CheckReport, Finding } from "@xrf/ipc/types/xrf-report";
import { TranslationParseResult, TranslationParseStats } from "@xrf/ipc/types/xrf-translation";

/**
 * Creates import stats with every count at zero.
 *
 * @param overrides - Counts to replace.
 * @returns The stats.
 */
export function mockTranslationParseStats(overrides: Partial<TranslationParseStats> = {}): TranslationParseStats {
  return {
    filesRead: 0,
    filesCreated: 0,
    filesUpdated: 0,
    filesUnchanged: 0,
    filesSkipped: 0,
    entriesRead: 0,
    entriesInserted: 0,
    entriesFilled: 0,
    entriesUnchanged: 0,
    entriesConflicted: 0,
    placeholdersAdded: 0,
    ...overrides,
  };
}

/**
 * Creates one check of an import report.
 *
 * @param id - Id of the check.
 * @param findings - Findings of the check.
 * @returns The check.
 */
export function mockTranslationParseCheck(id: string, findings: Array<Finding> = []): CheckReport {
  return { id, duration: null, findings, status: findings.length ? "failed" : "passed" };
}

/**
 * Creates the result of a completed import that wrote its files and has no findings.
 *
 * @param overrides - Fields to replace.
 * @returns The result.
 */
export function mockTranslationParseResult(overrides: Partial<TranslationParseResult> = {}): TranslationParseResult {
  return {
    outcome: "completed",
    duration: 10,
    language: "eng",
    isDryRun: false,
    stats: mockTranslationParseStats(),
    report: { checks: [], status: "passed" },
    ...overrides,
  };
}
