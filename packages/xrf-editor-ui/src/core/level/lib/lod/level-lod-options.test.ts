import { describe, expect, it } from "@jest/globals";

import { DEFAULT_LEVEL_LOD_OPTIONS, toLevelRendererLod } from "@/core/level/lib/lod/level-lod-options";
import { DEFAULT_RENDER_LOD_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";

describe("level LOD options", () => {
  it("draws at the game's own distance by default", () => {
    expect(toLevelRendererLod(DEFAULT_RENDER_LOD_SETTINGS, DEFAULT_LEVEL_LOD_OPTIONS, true)).toEqual(
      DEFAULT_RENDER_LOD_SETTINGS
    );
  });

  // Screen area falls with the square of the distance, so twice the distance needs four times the detail scale.
  it("scales the engine's detail by the square of the distance asked for", () => {
    expect(toLevelRendererLod(DEFAULT_RENDER_LOD_SETTINGS, { distance: 2 }, true).geometryLod).toBeCloseTo(
      DEFAULT_RENDER_LOD_SETTINGS.geometryLod * 4
    );
    expect(toLevelRendererLod(DEFAULT_RENDER_LOD_SETTINGS, { distance: 0.5 }, true).geometryLod).toBeCloseTo(
      DEFAULT_RENDER_LOD_SETTINGS.geometryLod / 4
    );
  });

  it("leaves the thresholds alone and carries the toggle", () => {
    const lod = toLevelRendererLod(DEFAULT_RENDER_LOD_SETTINGS, { distance: 2 }, false);

    expect(lod.isImpostors).toBe(false);
    expect([lod.ssaA, lod.ssaB, lod.ssaDiscard]).toEqual([
      DEFAULT_RENDER_LOD_SETTINGS.ssaA,
      DEFAULT_RENDER_LOD_SETTINGS.ssaB,
      DEFAULT_RENDER_LOD_SETTINGS.ssaDiscard,
    ]);
  });

  // The toolbar cannot turn on impostors that the settings disable.
  it("turns impostors off where either the settings or the toolbar does", () => {
    const off = { ...DEFAULT_RENDER_LOD_SETTINGS, isImpostors: false };

    expect(toLevelRendererLod(off, DEFAULT_LEVEL_LOD_OPTIONS, true).isImpostors).toBe(false);
    expect(toLevelRendererLod(DEFAULT_RENDER_LOD_SETTINGS, DEFAULT_LEVEL_LOD_OPTIONS, false).isImpostors).toBe(false);
    expect(toLevelRendererLod({ ...off, geometryLod: 1.5 }, { distance: 2 }, true).geometryLod).toBeCloseTo(6);
  });
});
