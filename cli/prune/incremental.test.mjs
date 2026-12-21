import { findStaleIncrementalDirectories } from "./incremental.mjs";

const DIRECTORY = { directory: "incremental/xrf_math-0", crate: "xrf_math", writtenAt: 1_500 };

function createUnit(startedAt, builtAt, crate = "xrf_math") {
  return { crate, startedAt, builtAt };
}

describe("findStaleIncrementalDirectories", () => {
  test("takes the directory of a stale unit alone", () => {
    const stale = createUnit(1_000, 2_000);
    const later = createUnit(5_000, 6_000);
    const units = [stale, later, createUnit(1_000, 2_000, "xrf_game")];

    expect(findStaleIncrementalDirectories([DIRECTORY], units, new Set([stale]), 0)).toEqual([DIRECTORY]);
    expect(findStaleIncrementalDirectories([DIRECTORY], units, new Set([later]), 0)).toEqual([]);
  });

  test("keeps one that a unit in use built beside may own", () => {
    const stale = createUnit(1_000, 2_000);
    const used = createUnit(1_200, 1_900);

    expect(findStaleIncrementalDirectories([DIRECTORY], [stale, used], new Set([stale]), 0)).toEqual([]);
  });

  test("takes one no unit claims once it is old enough", () => {
    expect(findStaleIncrementalDirectories([DIRECTORY], [], new Set(), 1_000)).toEqual([]);
    expect(findStaleIncrementalDirectories([DIRECTORY], [], new Set(), 2_000)).toEqual([DIRECTORY]);
  });
});
