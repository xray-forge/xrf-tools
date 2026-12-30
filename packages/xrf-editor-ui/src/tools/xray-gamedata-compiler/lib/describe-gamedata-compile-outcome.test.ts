import { describe, expect, it } from "@jest/globals";
import { GamedataCompileResult } from "@xrf/ipc/types/xray-asset-pipeline";
import { GamedataCompileRequest, GamedataCompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

import { describeGamedataCompileOutcome } from "./describe-gamedata-compile-outcome";

const REQUEST: GamedataCompileRequest = {
  rawdata: "C:\\Mods\\rawdata",
  gamedata: "C:\\Games\\CoP\\gamedata",
  profile: "dev",
  targets: { rules: [], levels: [] },
  isClean: false,
};

function compiled(patch: Partial<GamedataCompileResult> = {}): GamedataCompileSummary {
  return {
    outcome: "completed",
    result: {
      rules: { kept: { written: 3, unchanged: 1, current: 8 } },
      refused: [],
      incomplete: [],
      orphans: [],
      removed: [],
      stale: [],
      replacedSpawns: [],
      timings: { rules: {}, levelParts: [] },
      ...patch,
    },
  };
}

function outcome(patch: Partial<IJobOutcome<GamedataCompileSummary>>): IJobOutcome<GamedataCompileSummary> {
  return { isCancelRequested: false, result: null, error: null, ...patch };
}

describe("describeGamedataCompileOutcome", () => {
  it("reports a clean compile as a success counting what it wrote", () => {
    const notice: IJobNotice = describeGamedataCompileOutcome(REQUEST, outcome({ result: compiled() }));

    expect(notice.severity).toBe(ENotificationSeverity.SUCCESS);
    expect(notice.details).toContain("3 file(s) written, 1 unchanged, 8 up to date.");
  });

  it("warns where the compile left a file stale", () => {
    const notice: IJobNotice = describeGamedataCompileOutcome(
      REQUEST,
      outcome({ result: compiled({ stale: [{ path: "levels\\l01", reason: "levels/l01.level changed" }] }) })
    );

    expect(notice.severity).toBe(ENotificationSeverity.WARNING);
    expect(notice.details).toContain("1 file(s) to look at.");
  });

  it("warns that a replaced game spawn breaks saved games", () => {
    const notice: IJobNotice = describeGamedataCompileOutcome(
      REQUEST,
      outcome({ result: compiled({ replacedSpawns: ["spawns\\all.spawn"] }) })
    );

    expect(notice.severity).toBe(ENotificationSeverity.WARNING);
    expect(notice.details).toContain("spawns\\all.spawn was compiled anew");
  });

  it("warns that the CPU traced a level's rays in a GPU's place", () => {
    const notice: IJobNotice = describeGamedataCompileOutcome(
      REQUEST,
      outcome({
        result: compiled({
          timings: {
            rules: {},
            levelParts: [
              {
                level: "levels\\l01",
                part: "level-ai",
                start: 0,
                duration: 5,
                steps: [{ step: "ai", duration: 5, tracedOn: { kind: "cpu", fallback: "no Vulkan" }, phases: [] }],
              },
            ],
          },
        }),
      })
    );

    expect(notice.severity).toBe(ENotificationSeverity.WARNING);
    expect(notice.details).toContain("Rays traced on the CPU (ai), as no GPU could: no Vulkan");
  });

  it("reports a cancelled compile as having left the gamedata as it was", () => {
    const notice: IJobNotice = describeGamedataCompileOutcome(
      REQUEST,
      outcome({ result: { outcome: "cancelled", result: null } })
    );

    expect(notice.severity).toBe(ENotificationSeverity.INFO);
    expect(notice.details).toContain("the gamedata is as it was");
  });

  it("reports a failure with the reason", () => {
    const notice: IJobNotice = describeGamedataCompileOutcome(
      REQUEST,
      outcome({ error: new Error("was compiled with the profile release") })
    );

    expect(notice.severity).toBe(ENotificationSeverity.ERROR);
    expect(notice.details).toContain("was compiled with the profile release");
  });
});
