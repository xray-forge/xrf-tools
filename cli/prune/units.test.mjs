import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

import { parseSource, readUnits, toFingerprintHash } from "./units.mjs";

describe("toFingerprintHash", () => {
  test("writes a hash as Cargo's hash files hold it", () => {
    expect(toFingerprintHash(15883829459902545255n)).toBe("673d60d6bcb26edc");
    expect(toFingerprintHash(1)).toBe("0100000000000000");
  });
});

describe("parseSource", () => {
  test("names a registry release, a Git commit or the workspace", () => {
    expect(
      parseSource(
        "C:\\t\\syn.d: C:\\Users\\a\\.cargo\\registry\\src\\index.crates.io-19\\syn-2.0.119\\src\\lib.rs C:\\b.rs"
      )
    ).toBe("syn-2.0.119");
    expect(parseSource("/t/hal.d: /Users/a\\ b/.cargo/git/checkouts/xrf-wgpu-31cd/9d0b968/wgpu-hal/build.rs\n")).toBe(
      "9d0b968"
    );
    expect(parseSource("/t/math.d: crates/xrf-math/src/lib.rs crates/xrf-math/src/real.rs\n")).toBe("");
    expect(parseSource("")).toBeNull();
  });
});

describe("readUnits", () => {
  let profile;

  beforeEach(() => {
    profile = fs.mkdtempSync(path.join(os.tmpdir(), "xrf-prune-"));
  });

  afterEach(() => {
    fs.rmSync(profile, { recursive: true, force: true });
  });

  function writeUnit(name, hash, files) {
    for (const [file, text] of Object.entries(files)) {
      const target = path.join(profile, "build", name, hash, file);

      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, text);
    }
  }

  test("reads a unit with its dependencies' hashes unrounded", () => {
    writeUnit("xrf-math", "5bea189d314636de", {
      "fingerprint/test-lib-xrf_math.json":
        '{"features":"[]","profile":4818605797212310546,"rustflags":[],"config":1,"compile_kind":0,' +
        '"deps":[[1,"glam",false,15883829459902545255]]}',
      "fingerprint/test-lib-xrf_math": "0100000000000000",
      "out/xrf_math.d": "xrf_math.d: crates/xrf-math/src/lib.rs\n",
    });

    const [unit] = readUnits(profile);

    expect(unit).toMatchObject({
      package: "xrf-math",
      target: "test-lib-xrf_math",
      crate: "xrf_math",
      features: "[]",
      hash: "0100000000000000",
      source: "",
      dependencies: ["673d60d6bcb26edc"],
    });
    expect(unit.variant).toContain("4818605797212310546");
  });

  test.each([
    ["lib-xrf_math", "xrf_math"],
    ["bin-xrf-game", "xrf_game"],
    ["test-integration-test-ui", "ui"],
    ["build-script-build-script-build", "build_script_build"],
  ])("names the crate of '%s' as rustc does", (target, crate) => {
    writeUnit("xrf-any", "0000000000000001", {
      [`fingerprint/${target}.json`]:
        '{"features":"[]","profile":1,"rustflags":[],"config":1,"compile_kind":0,"deps":[]}',
      [`fingerprint/${target}`]: "0100000000000000",
    });

    expect(readUnits(profile)).toMatchObject([{ target, crate }]);
  });

  test("leaves out what holds no readable fingerprint", () => {
    writeUnit("xrf-math", "0000000000000001", { "out/xrf_math.d": "" });
    writeUnit("xrf-math", "0000000000000002", { "fingerprint/lib-xrf_math.json": "{" });

    expect(readUnits(profile)).toEqual([]);
  });
});
