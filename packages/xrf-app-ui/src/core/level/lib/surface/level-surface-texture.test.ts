import { describe, expect, it } from "@jest/globals";

import {
  describeLevelSurfaceTexture,
  ETextureResidency,
  ILevelSurfaceTexture,
} from "@/core/level/lib/surface/level-surface-texture";

function uploaded(reference: string, upload: string | null = null): ILevelSurfaceTexture {
  return { reason: null, reference, state: ETextureResidency.RESIDENT, upload };
}

describe("describeLevelSurfaceTexture", () => {
  it("says only the reference where there is nothing to report", () => {
    expect(describeLevelSurfaceTexture(uploaded("decal\\decal_poteki"))).toBe("decal\\decal_poteki");
  });

  it("says how an uploaded texture was sampled", () => {
    expect(describeLevelSurfaceTexture(uploaded("decal\\decal_poteki", "1 level · linear · clamped · aniso 1"))).toBe(
      "decal\\decal_poteki · 1 level · linear · clamped · aniso 1"
    );
  });

  it("carries the reason a checker stands in", () => {
    expect(
      describeLevelSurfaceTexture({
        reason: "Nothing in the mounted roots answers to it",
        reference: "decal\\decal_poteki",
        state: ETextureResidency.FALLBACK,
        upload: null,
      })
    ).toBe("decal\\decal_poteki · a checker stands in: Nothing in the mounted roots answers to it");
  });

  it("says a texture has not been read yet", () => {
    expect(
      describeLevelSurfaceTexture({
        reason: null,
        reference: "wall\\wall_panel",
        state: ETextureResidency.UNREQUESTED,
        upload: null,
      })
    ).toBe("wall\\wall_panel · not read yet");
  });

  it("says a texture not resident waits for what reads it, with no checker", () => {
    expect(
      describeLevelSurfaceTexture({
        reason: null,
        reference: "terrain\\terrain_zaton",
        state: ETextureResidency.NOT_RESIDENT,
        upload: null,
      })
    ).toBe("terrain\\terrain_zaton · held until an parallax occlusion or the height maps view reads it");
  });
});
