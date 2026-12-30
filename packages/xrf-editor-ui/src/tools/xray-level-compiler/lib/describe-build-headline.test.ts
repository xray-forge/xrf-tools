import { describe, expect, it } from "@jest/globals";
import { LevelCompileReport } from "@xrf/ipc/types/xray-level-compiler";
import { LevelBuildReport } from "@xrf/ipc/types/xray-level-rawdata";

import { describeBuildHeadline } from "./describe-build-headline";

const REPORT = { source: "scene.level", destination: "levels\\test" } as LevelBuildReport;
const COMPILE: LevelCompileReport = {
  level: "levels\\test",
  steps: [
    {
      step: "geometry",
      duration: 1000,
      run: { kind: "geometryCompiler", stats: { visuals: 1, triangles: 2, trees: 0, progressive: 0, sectors: 1 } },
      phases: [{ name: "mesh", start: 0, duration: 400 }],
    },
    {
      step: "details",
      duration: 500,
      run: {
        kind: "detailLighter",
        slots: { unplanted: 0, emptied: 0, untouched: 0, lit: 1 },
        tracedOn: { kind: "cpu", fallback: null },
      },
      phases: [],
    },
  ],
};

describe("describeBuildHeadline", () => {
  it("names the build alone where nothing was compiled", () => {
    expect(describeBuildHeadline(REPORT, null, false)).toBe("Built scene.level into levels\\test");
  });

  it("names the steps the compile ran", () => {
    expect(describeBuildHeadline(REPORT, COMPILE, false)).toContain("compiled it: geometry, details");
  });

  it("says a compile stopped after the build keeps what it wrote", () => {
    expect(describeBuildHeadline(REPORT, null, true)).toContain("the compile was stopped");
  });
});
