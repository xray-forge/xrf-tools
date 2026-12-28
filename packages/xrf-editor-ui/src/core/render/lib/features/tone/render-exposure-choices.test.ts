import { describe, expect, it } from "@jest/globals";
import { ERenderColorSpace, ERenderLightLevel } from "@xrf/ipc/types/xrf-renderer-contract";

import { formatLowLuminance, RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/features/tone/render-exposure-choices";
import { DEFAULT_RENDER_EXPOSURE_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { ERenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";

describe("formatLowLuminance", () => {
  it("keeps the four decimals a luminance floor is set in", () => {
    expect(formatLowLuminance(0.0001)).toBe("0.0001");
  });
});

describe("RENDER_EXPOSURE_SETTINGS", () => {
  it("offers the sky's adaptation only at the anchored level of linear light", () => {
    function isInert(colorSpace: ERenderColorSpace, lightLevel: ERenderLightLevel): boolean | undefined {
      return RENDER_EXPOSURE_SETTINGS.skyAdaptation.isInert?.(DEFAULT_RENDER_EXPOSURE_SETTINGS, {
        ...RENDER_PRESETS[ERenderPreset.BASE],
        colorSpace,
        lightLevel,
      });
    }

    expect(isInert(ERenderColorSpace.LINEAR, ERenderLightLevel.ANCHORED)).toBe(false);
    expect(isInert(ERenderColorSpace.LINEAR, ERenderLightLevel.PHYSICAL)).toBe(true);
    expect(isInert(ERenderColorSpace.GAMMA, ERenderLightLevel.ANCHORED)).toBe(true);
  });
});
