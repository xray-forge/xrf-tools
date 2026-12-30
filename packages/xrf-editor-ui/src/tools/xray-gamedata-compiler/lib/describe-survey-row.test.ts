import { describe, expect, it } from "@jest/globals";
import { GamedataSurveyRow } from "@xrf/ipc/types/xray-asset-pipeline";

import { describeSurveyRow } from "./describe-survey-row";

function row(patch: Partial<GamedataSurveyRow>): GamedataSurveyRow {
  return { current: 0, stale: 0, unbuilt: 0, firstStale: null, ...patch };
}

describe("describeSurveyRow", () => {
  it("says a row whose every file is current is up to date", () => {
    expect(describeSurveyRow(row({ current: 12 }))).toBe("12 file(s), up to date");
  });

  it("says a row no compile built was never compiled", () => {
    expect(describeSurveyRow(row({ unbuilt: 5 }))).toBe("5 file(s), never compiled");
  });

  it("counts what changed since the last compile, and names what changed first", () => {
    const description: string = describeSurveyRow(
      row({
        current: 9,
        stale: 2,
        unbuilt: 1,
        firstStale: { path: "levels\\l01", reason: "levels/l01.level changed" },
      })
    );

    expect(description).toBe("1 of 12 never compiled; 2 of 12 changed since compiled; first: levels/l01.level changed");
  });

  it("counts a partly compiled row's files never compiled against all of them", () => {
    expect(describeSurveyRow(row({ current: 120, unbuilt: 1 }))).toBe("1 of 121 never compiled");
  });
});
