import { LtxAnchoredFinding } from "@xrf/ipc/types/xrf-ltx-inspect";
import { LtxFinding, LtxFindingKind } from "@xrf/ipc/types/xrf-ltx-project";
import { ECodeLineMark } from "@xrf/ui/code/lines";

/**
 * Gutter mark of each kind of finding.
 */
const FINDING_MARKS: Record<LtxFindingKind, ECodeLineMark> = {
  dialect: ECodeLineMark.WARNING,
  include: ECodeLineMark.ERROR,
  inheritance: ECodeLineMark.ERROR,
  parse: ECodeLineMark.ERROR,
  rootKeys: ECodeLineMark.ERROR,
  schema: ECodeLineMark.ERROR,
  unreadable: ECodeLineMark.ERROR,
};

/**
 * Formats a finding's message, followed by the engine's behaviour when the dialect describes it.
 */
export function toFindingMessage(finding: LtxFinding): string {
  return finding.engineBehaviour ? `${finding.message}. ${finding.engineBehaviour}` : finding.message;
}

/**
 * Returns the gutter mark of a finding.
 */
export function toFindingMark(finding: LtxAnchoredFinding): ECodeLineMark {
  return FINDING_MARKS[finding.kind];
}

/**
 * Returns the gutter mark of each line of one config that has findings.
 *
 * A line with several findings gets the worst mark. Findings without a line are left out; the Problems panel shows
 * them.
 *
 * @param findings - Findings in any order.
 * @param path - Engine path of the config shown.
 */
export function toFindingMarks(
  findings: ReadonlyArray<LtxAnchoredFinding>,
  path: string
): ReadonlyMap<number, ECodeLineMark> {
  const marks: Map<number, ECodeLineMark> = new Map();

  for (const finding of findings) {
    if (finding.file !== path || finding.line === null) {
      continue;
    }

    const mark: ECodeLineMark = toFindingMark(finding);

    if (mark === ECodeLineMark.ERROR || !marks.has(finding.line)) {
      marks.set(finding.line, mark);
    }
  }

  return marks;
}

/**
 * Sorts findings by config, then by line, so each file appears once.
 */
export function toOrderedFindings(findings: ReadonlyArray<LtxAnchoredFinding>): Array<LtxAnchoredFinding> {
  return [...findings].sort((first: LtxAnchoredFinding, second: LtxAnchoredFinding) => {
    const byFile: number = (first.file ?? "").localeCompare(second.file ?? "");

    return byFile === 0 ? (first.line ?? 0) - (second.line ?? 0) : byFile;
  });
}
