import { Finding } from "@xrf/ipc/types/xrf-report";
import { TranslationParseResult } from "@xrf/ipc/types/xrf-translation";

/**
 * Lists every finding of an import, check by check, in report order.
 */
export function listTranslationParseFindings(result: TranslationParseResult): Array<Finding> {
  return result.report.checks.flatMap((check) => check.findings);
}
