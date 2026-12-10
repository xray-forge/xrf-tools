import { describe, expect, it } from "@jest/globals";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";

import { describeLevelLoad } from "@/core/level/lib/load/level-load-progress";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";

function mockLoad(load: Partial<RenderLoadReport>): RenderLoadReport {
  return mockRenderLoadReport({ sectors: 118, sectorsTotal: 118, textures: 1062, texturesTotal: 1062, ...load });
}

describe("describeLevelLoad", () => {
  it("counts sectors while any is still being read", () => {
    expect(describeLevelLoad(mockLoad({ sectors: 28, textures: 258, texturesTotal: 310 }))).toBe(
      "Reading sectors, 28 of 118"
    );
  });

  it("counts textures once every sector is in", () => {
    expect(describeLevelLoad(mockLoad({ textures: 599, texturesTotal: 636 }))).toBe("Uploading textures, 599 of 636");
  });

  // Grass, lights and particles are read beside the sectors, and on a debug build the grass comes last by seconds.
  it("says what is still read beside the sectors once they and their textures are all in", () => {
    expect(describeLevelLoad(mockLoad({}))).toBe("Reading spawned objects, grass, lights and particles");
  });

  it("says what the caller names once the sectors and textures are all in", () => {
    expect(describeLevelLoad(mockLoad({}), "Compiling the scene's objects")).toBe("Compiling the scene's objects");
  });
});
