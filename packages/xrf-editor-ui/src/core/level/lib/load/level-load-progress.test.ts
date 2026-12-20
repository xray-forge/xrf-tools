import { describe, expect, it } from "@jest/globals";
import { RenderLoadDurations, RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";

import { describeLevelLoad } from "@/core/level/lib/load/level-load-progress";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";

const READ: RenderLoadDurations = { grass: 5, lights: 3, particles: 4, ready: null, sectors: 1, spawn: 2 };

const NONE_READ: RenderLoadDurations = {
  grass: null,
  lights: null,
  particles: null,
  ready: null,
  sectors: null,
  spawn: null,
};

function mockLoad(load: Partial<RenderLoadReport>, durations: Partial<RenderLoadDurations> = {}): RenderLoadReport {
  return mockRenderLoadReport({
    durations: { ...READ, ...durations },
    models: 949,
    modelsTotal: 949,
    sectors: 118,
    sectorsTotal: 118,
    textures: 1062,
    texturesTotal: 1062,
    textureBytes: 0,
    ...load,
  });
}

describe("describeLevelLoad", () => {
  it("counts sectors while any is still being read", () => {
    expect(describeLevelLoad(mockLoad({ sectors: 28, textures: 258, texturesTotal: 310 }, { sectors: null }))).toBe(
      "Reading sectors, 28 of 118"
    );
  });

  it("counts the objects' models once every sector is in, named as the caller names them", () => {
    const load: RenderLoadReport = mockLoad({ models: 120 }, { spawn: null });

    expect(describeLevelLoad(load)).toBe("Reading spawned objects, 120 of 949");
    expect(describeLevelLoad(load, "Compiling the scene's objects")).toBe("Compiling the scene's objects, 120 of 949");
  });

  it("counts no models before they are known", () => {
    expect(describeLevelLoad(mockLoad({ models: 0, modelsTotal: 0 }, { spawn: null }))).toBe("Reading spawned objects");
  });

  // On a debug build the grass comes last by seconds.
  it("says what is still read beside the models once they are in", () => {
    expect(describeLevelLoad(mockLoad({ textures: 599 }, { grass: null }))).toBe("Reading grass, lights and particles");
  });

  it("counts textures once everything sampling them is read", () => {
    expect(describeLevelLoad(mockLoad({ textures: 599, texturesTotal: 636 }))).toBe("Uploading textures, 599 of 636");
  });

  // The renderer gives up on a sector it cannot read and counts it nowhere.
  it("leaves the sectors behind though one failed", () => {
    expect(describeLevelLoad(mockLoad({ sectors: 117, textures: 5 }))).toBe("Uploading textures, 5 of 1,062");
  });

  it("goes on to each next step once, whichever textures settle meanwhile", () => {
    const steps: Array<string> = [
      mockLoad({ models: 0, modelsTotal: 0, sectors: 0, textures: 0, texturesTotal: 0 }, NONE_READ),
      mockLoad({ models: 16, sectors: 60, textures: 9, texturesTotal: 9 }, NONE_READ),
      mockLoad({ models: 16, textures: 9, texturesTotal: 9 }, { ...NONE_READ, sectors: 1 }),
      mockLoad({ models: 500, textures: 80, texturesTotal: 300 }, { ...NONE_READ, sectors: 1 }),
      mockLoad({ textures: 600, texturesTotal: 600 }, { grass: null, lights: null }),
      mockLoad({ textures: 600, texturesTotal: 640 }),
      mockLoad({ textures: 640, texturesTotal: 640 }),
    ].map((load) => describeLevelLoad(load));

    expect(steps).toEqual([
      "Reading sectors, 0 of 118",
      "Reading sectors, 60 of 118",
      "Reading spawned objects, 16 of 949",
      "Reading spawned objects, 500 of 949",
      "Reading grass, lights and particles",
      "Uploading textures, 600 of 640",
      "Uploading textures, 640 of 640",
    ]);
  });
});
