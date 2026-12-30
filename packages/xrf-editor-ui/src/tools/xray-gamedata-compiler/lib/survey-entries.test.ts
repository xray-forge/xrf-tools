import { describe, expect, it } from "@jest/globals";
import { GamedataSurvey, GamedataSurveyRow } from "@xrf/ipc/types/xray-asset-pipeline";

import { IGamedataSurveyEntry, keepShown, listKindEntries, listLevelEntries } from "./survey-entries";

const ROW: GamedataSurveyRow = { current: 1, stale: 0, unbuilt: 0, firstStale: null };

const SURVEY: GamedataSurvey = {
  profile: null,
  kinds: { level: ROW, kept: ROW },
  levels: { l02: ROW, l01: ROW },
  refused: [],
  orphans: [],
};

describe("survey entries", () => {
  it("lists kinds in the order a compile builds them, and levels by name", () => {
    expect(listKindEntries(SURVEY).map((entry: IGamedataSurveyEntry<string>) => entry.label)).toEqual([
      "Kept files",
      "Levels",
    ]);
    expect(listLevelEntries(SURVEY).map((entry: IGamedataSurveyEntry<string>) => entry.key)).toEqual(["l01", "l02"]);
  });

  it("keeps the chosen keys as they are where the survey shows them all, and drops the rest otherwise", () => {
    const entries: Array<IGamedataSurveyEntry<string>> = listLevelEntries(SURVEY);
    const chosen: ReadonlyArray<string> = ["l01", "l02"];

    expect(keepShown(chosen, entries)).toBe(chosen);
    expect(keepShown(["l01", "l03"], entries)).toEqual(["l01"]);
  });
});
