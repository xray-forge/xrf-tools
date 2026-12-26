import { describe, expect, it } from "@jest/globals";
import { JobProgress, ProgressScope, ProgressUnit } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import {
  describeActiveProgress,
  formatProgressCounts,
  formatProgressRate,
  formatProgressUnits,
  toProgressPercent,
} from "./progress-format";

function scope(id: string, completed: number, total: Nullable<number>, unit: ProgressUnit = "items"): ProgressScope {
  return { id, completed, total, unit };
}

function progress(scopes: Array<ProgressScope>, detail: Nullable<string> = null): JobProgress {
  return { scopes, duration: 1000, detail };
}

describe("formatProgressUnits", () => {
  it("reads bytes as a size and items as a grouped count", () => {
    expect(formatProgressUnits(45_000, "bytes")).toBe("43.9 KB");
    expect(formatProgressUnits(45_000, "items")).toBe((45_000).toLocaleString());
  });
});

describe("formatProgressRate", () => {
  it("reads a rate in the unit the work was counted in", () => {
    expect(formatProgressRate(2_048, "bytes")).toBe("2 KB/s");
    expect(formatProgressRate(25_356.4, "items")).toBe(`${(25_356).toLocaleString()} items/s`);
  });
});

describe("formatProgressCounts", () => {
  it("groups a count of things", () => {
    expect(formatProgressCounts(scope("write", 45000, 100000))).toBe(
      `${(45000).toLocaleString()} / ${(100000).toLocaleString()}`
    );
  });

  it("renders a count of bytes as a size", () => {
    expect(formatProgressCounts(scope("write", 1024, 2048, "bytes"))).toBe("1 KB / 2 KB");
  });

  it("reports a bare count where there is no total", () => {
    expect(formatProgressCounts(scope("collect", 12, null))).toBe("12");
  });
});

describe("toProgressPercent", () => {
  it("measures how far a countable scope has got", () => {
    expect(toProgressPercent(scope("write", 25, 100))).toBe(25);
  });

  it("refuses to measure a scope that does not know its size", () => {
    // A pack still walking its source has no total yet.
    expect(toProgressPercent(scope("collect", 12, null))).toBeNull();
  });

  it("treats a zero total as unknown rather than finished", () => {
    expect(toProgressPercent(scope("write", 0, 0))).toBeNull();
  });

  it("clamps a scope that overshot its total", () => {
    // An unpack counts directory rows it never wrote, so a scope can overshoot.
    expect(toProgressPercent(scope("write", 120, 100))).toBe(100);
  });
});

describe("describeActiveProgress", () => {
  it("says nothing when there is no snapshot yet", () => {
    expect(describeActiveProgress(null)).toBe("");
  });

  it("names the scopes too deep to draw", () => {
    expect(
      describeActiveProgress(progress([scope("verify", 2, 7), scope("textures", 1, 3), scope("assets", 400, 40000)]))
    ).toBe("assets");
  });

  it("prefers a deeper scope to the job's own detail", () => {
    expect(
      describeActiveProgress(
        progress([scope("verify", 2, 7), scope("textures", 1, 3), scope("assets", 400, 40000)], "act_hood.dds")
      )
    ).toBe("assets");
  });

  it("falls back to the detail a sequential run reports", () => {
    expect(describeActiveProgress(progress([scope("write", 3, 9)], "meshes/actor.ogf"))).toBe("meshes/actor.ogf");
  });

  it("says nothing when a parallel run declines to name an entry", () => {
    // A parallel operation names no entry, since one worker's would keep changing.
    expect(describeActiveProgress(progress([scope("write", 3, 9)]))).toBe("");
  });
});
