import { describe, expect, it } from "@jest/globals";
import { ERenderAntialiasing, ERenderColorSpace, ERenderTonemapMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { RENDER_UPSCALING_SETTINGS } from "@/core/render/lib/features/image/render-upscaling-choices";
import { isRenderSettingInert } from "@/core/render/lib/features/render-setting";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";

/** DLSS over gamma lighting and the engine's tonemap, the one way the scene holds no linear light. */
const FEATURES: IRenderFeatureSettings = {
  ...RENDER_PRESETS[ERenderPreset.BASE],
  antialiasing: ERenderAntialiasing.DLSS,
  colorSpace: ERenderColorSpace.GAMMA,
  tonemap: ERenderTonemapMode.COMBINE,
};

/**
 * @param features - Every feature as drawn.
 * @returns Whether ray reconstruction shows disabled with them.
 */
function isRayReconstructionInert(features: IRenderFeatureSettings): boolean {
  return isRenderSettingInert(RENDER_UPSCALING_SETTINGS.isRayReconstructed, features.upscaling, features);
}

describe("RENDER_UPSCALING_SETTINGS", () => {
  // As `RenderViewOptions::is_scene_linear` decides: the Output tonemap or linear lighting.
  it("offers ray reconstruction wherever the renderer reconstructs: DLSS over linear light", () => {
    expect(isRayReconstructionInert(FEATURES)).toBe(true);
    expect(isRayReconstructionInert({ ...FEATURES, tonemap: ERenderTonemapMode.OUTPUT })).toBe(false);
    expect(isRayReconstructionInert({ ...FEATURES, colorSpace: ERenderColorSpace.LINEAR })).toBe(false);
    expect(
      isRayReconstructionInert({
        ...FEATURES,
        antialiasing: ERenderAntialiasing.TAA,
        colorSpace: ERenderColorSpace.LINEAR,
      })
    ).toBe(true);
  });
});
