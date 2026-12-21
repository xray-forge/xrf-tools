import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

import { BUILD_LOCK, runUnderBuildLock } from "./lock.mjs";

describe("runUnderBuildLock", () => {
  let profile;

  beforeEach(() => {
    profile = fs.mkdtempSync(path.join(os.tmpdir(), "xrf-it's locked-"));
    fs.writeFileSync(path.join(profile, BUILD_LOCK), "");
  });

  afterEach(() => {
    fs.rmSync(profile, { recursive: true, force: true });
  });

  test("runs nothing while another holds the lock, and runs again once it is given back", async () => {
    const ran = [];

    const isOuterRun = await runUnderBuildLock(profile, async () => {
      ran.push("outer");
      expect(await runUnderBuildLock(profile, () => ran.push("inner"))).toBe(false);
    });

    expect(isOuterRun).toBe(true);
    expect(await runUnderBuildLock(profile, () => ran.push("after"))).toBe(true);
    expect(ran).toEqual(["outer", "after"]);
  }, 30_000);
});
