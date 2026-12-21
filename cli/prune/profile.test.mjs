import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

import { findStaleDirectories, removeDirectories } from "./profile.mjs";
import { parseLockfile } from "./stale.mjs";

const LOCKED = parseLockfile('[[package]]\nname = "xrf-math"\nversion = "0.1.0"\n');
const FINGERPRINT = '{"features":"[]","profile":1,"rustflags":[],"config":1,"compile_kind":0,"deps":[]}';

describe("a profile's stale directories", () => {
  let profile;

  beforeEach(() => {
    profile = fs.mkdtempSync(path.join(os.tmpdir(), "xrf-prune-"));
  });

  afterEach(() => {
    fs.rmSync(profile, { recursive: true, force: true });
  });

  function write(file, text) {
    fs.mkdirSync(path.dirname(path.join(profile, file)), { recursive: true });
    fs.writeFileSync(path.join(profile, file), text);
  }

  function writeUnit(name, crate) {
    write(`build/${name}/01/fingerprint/lib-${crate}.json`, FINGERPRINT);
    write(`build/${name}/01/fingerprint/lib-${crate}`, name);
    write(`build/${name}/01/out/lib${crate}.rlib`, "output");
    write(`incremental/${crate}-0/s-0/dep-graph.bin`, "graph");
  }

  test("are found with what removing them frees, and removed with nothing else", () => {
    writeUnit("xrf-math", "xrf_math");
    writeUnit("xrf-gone", "xrf_gone");
    write("xrf-gone.exe", "");

    const { stale, total } = findStaleDirectories(profile, LOCKED, 0);
    const unit = path.join(profile, "build", "xrf-gone", "01");
    const incremental = path.join(profile, "incremental", "xrf_gone-0");

    expect(total).toBe(4);
    expect(stale).toEqual([
      { directory: unit, crate: "xrf-gone", size: FINGERPRINT.length + "xrf-gone".length + "output".length },
      { directory: incremental, crate: "xrf-gone", size: "graph".length },
    ]);
    expect(fs.existsSync(unit)).toBe(true);

    expect(removeDirectories(stale)).toEqual(stale);
    expect(fs.existsSync(unit)).toBe(false);
    expect(fs.existsSync(incremental)).toBe(false);
    expect(fs.existsSync(path.join(profile, "build", "xrf-math", "01", "out", "libxrf_math.rlib"))).toBe(true);
    expect(fs.existsSync(path.join(profile, "incremental", "xrf_math-0"))).toBe(true);
    expect(fs.existsSync(path.join(profile, "xrf-gone.exe"))).toBe(true);
  });

  test("count a file linked from elsewhere as freeing nothing", () => {
    writeUnit("xrf-gone", "xrf_gone");
    fs.linkSync(path.join(profile, "build/xrf-gone/01/out/libxrf_gone.rlib"), path.join(profile, "libxrf_gone.rlib"));

    expect(findStaleDirectories(profile, LOCKED, 0).stale[0].size).toBe(FINGERPRINT.length + "xrf-gone".length);
  });

  test("are not guessed at in a build directory laid out another way", () => {
    write("build/xrf-math-01/out/libxrf_math.rlib", "output");

    expect(() => findStaleDirectories(profile, LOCKED, 0)).toThrow("lays its build directory out another way");
  });
});
