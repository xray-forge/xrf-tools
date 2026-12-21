import { findStaleUnits, parseLockfile } from "./stale.mjs";

const LOCKED = parseLockfile(`
[[package]]
name = "xrf-math"
version = "0.1.0"

[[package]]
name = "xrf-game"
version = "0.1.0"

[[package]]
name = "xrf-hash"
version = "0.1.0"

[[package]]
name = "glam"
version = "0.34.3"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "syn"
version = "1.0.109"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "syn"
version = "2.0.119"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "wgpu"
version = "31.0.0"
source = "git+https://github.com/xray-forge/xrf-wgpu?rev=9d0b9684e758#9d0b9684e75827b10853da4dff421cd85d2c85ee"
`);

let hashes = 0;

function createUnit(name, builtAt, dependencies = [], overrides = {}) {
  hashes += 1;

  return {
    directory: `build/${name}/${hashes}`,
    package: name,
    target: `lib-${name}`,
    crate: name.replaceAll("-", "_"),
    variant: "dev",
    features: "[]",
    hash: String(hashes),
    source: "",
    dependencies: dependencies.map((unit) => unit.hash),
    startedAt: builtAt,
    builtAt,
    ...overrides,
  };
}

function findStale(units, usedSince = 0) {
  const stale = findStaleUnits(units, LOCKED, usedSince);

  return units.filter((unit) => stale.has(unit));
}

describe("findStaleUnits", () => {
  test("keeps units with one copy each", () => {
    const math = createUnit("xrf-math", 1);
    const game = createUnit("xrf-game", 2, [math]);

    expect(findStale([math, game])).toEqual([]);
  });

  test("takes a Git dependency of another commit and everything built on it", () => {
    const oldWgpu = createUnit("wgpu", 1, [], { source: "6582076" });
    const oldGame = createUnit("xrf-game", 2, [oldWgpu]);
    const wgpu = createUnit("wgpu", 3, [], { source: "9d0b968" });
    const game = createUnit("xrf-game", 4, [wgpu]);

    expect(findStale([oldWgpu, oldGame, wgpu, game])).toEqual([oldWgpu, oldGame]);
  });

  test("takes a release and a package the lockfile dropped", () => {
    const oldGlam = createUnit("glam", 5, [], { source: "glam-0.33.0" });
    const glam = createUnit("glam", 1, [], { source: "glam-0.34.3" });
    const renamed = createUnit("xrf-app", 5);

    expect(findStale([oldGlam, glam, renamed])).toEqual([oldGlam, renamed]);
  });

  test("keeps two locked releases of one package", () => {
    const first = createUnit("syn", 1, [], { source: "syn-1.0.109" });
    const second = createUnit("syn", 2, [], { source: "syn-2.0.119" });

    expect(findStale([first, second])).toEqual([]);
  });

  test("takes a copy a later one replaced once a dependency was added", () => {
    const math = createUnit("xrf-math", 1);
    const oldGame = createUnit("xrf-game", 2, [math]);
    const hash = createUnit("xrf-hash", 3);
    const game = createUnit("xrf-game", 4, [math, hash]);

    expect(findStale([math, oldGame, hash, game])).toEqual([oldGame]);
  });

  test("keeps copies whose dependencies differ in features, as two package selections build them", () => {
    const plainGlam = createUnit("glam", 1, [], { source: "glam-0.34.3" });
    const plainMath = createUnit("xrf-math", 2, [plainGlam]);
    const serdeGlam = createUnit("glam", 3, [], { source: "glam-0.34.3", features: '["serde"]' });
    const serdeMath = createUnit("xrf-math", 4, [serdeGlam]);

    expect(findStale([plainGlam, plainMath, serdeGlam, serdeMath])).toEqual([]);
  });

  test("keeps copies of other targets, features and profiles", () => {
    const units = [
      createUnit("xrf-math", 1),
      createUnit("xrf-math", 2, [], { target: "test-lib-xrf_math" }),
      createUnit("xrf-math", 3, [], { features: '["fixtures"]' }),
      createUnit("xrf-math", 4, [], { variant: "host" }),
    ];

    expect(findStale(units)).toEqual([]);
  });

  test("counts a unit as used when those built on it are", () => {
    const math = createUnit("xrf-math", 1);
    const game = createUnit("xrf-game", 10, [math]);
    const hash = createUnit("xrf-hash", 1);

    expect(findStale([math, game, hash], 5)).toEqual([hash]);
  });

  test("lets no failed build replace a finished one", () => {
    const math = createUnit("xrf-math", 1);
    const failed = createUnit("xrf-math", 2, [], { hash: "" });

    expect(findStale([math, failed])).toEqual([]);
  });
});
