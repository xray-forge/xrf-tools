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
    // One definition of the rule: two surfaces disagreeing about what a byte count looks like is the thing this
    // prevents, and the settings jobs panel reads the same counts these bars do.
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
    // The same two numbers read differently depending on the unit, which is why the unit travels with the scope rather
    // than being inferred by whoever draws it.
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
    // A pack walking its source has no total until the walk ends. Inventing one gives the user a number to act on.
    expect(toProgressPercent(scope("collect", 12, null))).toBeNull();
  });

  it("treats a zero total as unknown rather than finished", () => {
    // Dividing by it would report either nothing or everything, and both are claims the scope has not made.
    expect(toProgressPercent(scope("write", 0, 0))).toBeNull();
  });

  it("clamps a scope that overshot its total", () => {
    // An unpack counts directory rows it never wrote, and a total measured before the work can be an entry out. A bar
    // past its end reads as a broken tool rather than an imprecise count.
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
    // The deeper scope is the more specific answer. `detail` names whichever file a worker holds, which is a weaker
    // description of where the run actually is.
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
    // A parallel operation deliberately leaves `detail` empty: naming one arbitrary worker's entry reads as thrashing.
    expect(describeActiveProgress(progress([scope("write", 3, 9)]))).toBe("");
  });
});
