import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterAll, beforeAll, describe, expect, it } from "@jest/globals";

import { findLfsPointers } from "#/site/lfs-pointers";

describe("findLfsPointers", () => {
  let directory: string;

  beforeAll(() => {
    directory = mkdtempSync(join(tmpdir(), "xrf-docs-"));
    writeFileSync(
      join(directory, "missing.webp"),
      "version https://git-lfs.github.com/spec/v1\noid sha256:0\nsize 9\n"
    );
    writeFileSync(join(directory, "image.webp"), "RIFF");
    writeFileSync(join(directory, "empty.webp"), "");
  });

  afterAll(() => rmSync(directory, { recursive: true }));

  it("finds only the files Git has not fetched", async () => {
    expect(await findLfsPointers(directory, ["missing.webp", "image.webp", "empty.webp"])).toEqual(["missing.webp"]);
  });
});
