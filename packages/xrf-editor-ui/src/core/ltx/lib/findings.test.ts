import { describe, expect, it } from "@jest/globals";
import { LtxAnchoredFinding } from "@xrf/ipc/types/xrf-ltx-inspect";
import { LtxFindingKind } from "@xrf/ipc/types/xrf-ltx-project";
import { Nullable } from "@xrf/types";
import { ECodeLineMark } from "@xrf/ui/code/lines";

import { toFindingMark, toFindingMarks, toFindingMessage, toOrderedFindings } from "@/core/ltx/lib/findings";

const ENTRY: string = "configs\\system.ltx";
const FILE: string = "configs\\items\\w_base.ltx";

function findingOf(kind: LtxFindingKind, file: Nullable<string>, line: Nullable<number>): LtxAnchoredFinding {
  return {
    engineBehaviour: null,
    entry: ENTRY,
    field: null,
    file,
    kind,
    line,
    message: `${kind} at ${line}`,
    section: null,
  };
}

describe("toFindingMark", () => {
  it("should draw as a warning only what the engine loads anyway", () => {
    // The game starts with a dialect finding and misbehaves; any other kind stops it.
    expect(toFindingMark(findingOf("dialect", FILE, 1))).toBe(ECodeLineMark.WARNING);
    expect(toFindingMark(findingOf("parse", FILE, 1))).toBe(ECodeLineMark.ERROR);
    expect(toFindingMark(findingOf("scheme", FILE, 1))).toBe(ECodeLineMark.ERROR);
    expect(toFindingMark(findingOf("inheritance", FILE, 1))).toBe(ECodeLineMark.ERROR);
    expect(toFindingMark(findingOf("include", FILE, 1))).toBe(ECodeLineMark.ERROR);
    expect(toFindingMark(findingOf("unreadable", null, null))).toBe(ECodeLineMark.ERROR);
  });
});

describe("toFindingMessage", () => {
  it("should follow the message with what the engine does, where the dialect said", () => {
    expect(toFindingMessage(findingOf("scheme", FILE, 1))).toBe("scheme at 1");
    expect(toFindingMessage({ ...findingOf("dialect", FILE, 1), engineBehaviour: "silently dropped" })).toBe(
      "dialect at 1. silently dropped"
    );
  });
});

describe("toFindingMarks", () => {
  it("should mark only the lines of the config being drawn", () => {
    const marks: ReadonlyMap<number, ECodeLineMark> = toFindingMarks(
      [findingOf("scheme", FILE, 4), findingOf("scheme", "configs\\items\\w_other.ltx", 9)],
      FILE
    );

    expect([...marks.entries()]).toEqual([[4, ECodeLineMark.ERROR]]);
  });

  it("should keep a finding with no line out of the gutter", () => {
    // Only the Problems panel can show a finding without a line.
    expect(toFindingMarks([findingOf("dialect", FILE, null)], FILE).size).toBe(0);
  });

  it("should let the worst finding on a line decide its mark, whichever order they arrive in", () => {
    const warningFirst: ReadonlyMap<number, ECodeLineMark> = toFindingMarks(
      [findingOf("dialect", FILE, 7), findingOf("scheme", FILE, 7)],
      FILE
    );
    const errorFirst: ReadonlyMap<number, ECodeLineMark> = toFindingMarks(
      [findingOf("scheme", FILE, 7), findingOf("dialect", FILE, 7)],
      FILE
    );

    expect(warningFirst.get(7)).toBe(ECodeLineMark.ERROR);
    expect(errorFirst.get(7)).toBe(ECodeLineMark.ERROR);
  });
});

describe("toOrderedFindings", () => {
  it("should read by config and then down the file", () => {
    // Ordering by severity would list one file twice.
    const ordered: Array<LtxAnchoredFinding> = toOrderedFindings([
      findingOf("scheme", "configs\\z.ltx", 2),
      findingOf("scheme", FILE, 40),
      findingOf("dialect", FILE, 4),
    ]);

    expect(ordered.map((finding: LtxAnchoredFinding) => [finding.file, finding.line])).toEqual([
      [FILE, 4],
      [FILE, 40],
      ["configs\\z.ltx", 2],
    ]);
  });
});
