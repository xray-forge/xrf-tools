import { describe, expect, it } from "@jest/globals";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";

import { describeResolution, getLocatedAsset, listLocatedAssets } from "./resolution";

const DUMMY: XrayAsset = {
  container: {
    kind: "directory",
    relativePath: "textures\\ed\\ed_not_existing_texture.dds",
    root: "C:\\gamedata",
  },
  logicalPath: "textures\\ed\\ed_not_existing_texture.dds",
};

const BANK: XrayAsset = {
  container: { kind: "archive", path: "C:\\game\\db" },
  logicalPath: "meshes\\wpn\\wpn_ak74_hud.omf",
};

describe("getLocatedAsset", () => {
  it("counts a substituted reference as located", () => {
    // The engine's dummy is a real file that the game renders, so it counts as located.
    expect(getLocatedAsset({ assets: [DUMMY], kind: "resolved", searchPath: "asset root" })).toBe(DUMMY);
    expect(
      getLocatedAsset({
        assets: [DUMMY],
        fallback: "ed\\ed_not_existing_texture",
        kind: "substituted",
        searchPath: "install",
      })
    ).toBe(DUMMY);
  });

  it("locates nothing for every outcome without a file", () => {
    expect(getLocatedAsset({ kind: "missing", roots: ["C:\\gamedata"] })).toBeNull();
    expect(getLocatedAsset({ kind: "noScope" })).toBeNull();
    expect(getLocatedAsset({ kind: "rejected", reason: "not a logical path" })).toBeNull();
  });
});

describe("listLocatedAssets", () => {
  it("keeps every file a masked reference found", () => {
    // A motion reference may be a mask that matches several files.
    expect(listLocatedAssets({ assets: [BANK, DUMMY], kind: "resolved", searchPath: "asset root" })).toEqual([
      BANK,
      DUMMY,
    ]);
  });

  it("finds none for every outcome without a file", () => {
    expect(listLocatedAssets({ kind: "missing", roots: ["C:\\gamedata"] })).toEqual([]);
    expect(listLocatedAssets({ kind: "noScope" })).toEqual([]);
    expect(listLocatedAssets({ kind: "rejected", reason: "not a logical path" })).toEqual([]);
  });
});

describe("describeResolution", () => {
  it("names the step that answered, which is what explains an overlay surprise", () => {
    expect(describeResolution({ assets: [DUMMY], kind: "resolved", searchPath: "asset root" })).toBe(
      "Resolved in asset root"
    );
  });

  it("calls substitution out rather than presenting it as a plain resolution", () => {
    // The file on screen is then not the one the model requested.
    expect(
      describeResolution({
        assets: [DUMMY],
        fallback: "ed\\ed_not_existing_texture",
        kind: "substituted",
        searchPath: "install",
      })
    ).toBe("Missing, showing the engine placeholder from install");
  });

  it("separates a reference nobody could search for from one nobody found", () => {
    expect(describeResolution({ kind: "missing", roots: ["C:\\gamedata"] })).toBe("Not present in any searched source");
    expect(describeResolution({ kind: "noScope" })).toBe("No source was searchable for this visual");
    expect(describeResolution({ kind: "rejected", reason: "not a logical path" })).toBe(
      "Reference is not a usable asset path"
    );
  });
});
