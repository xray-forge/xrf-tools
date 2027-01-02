import { describe, expect, it } from "@jest/globals";
import {
  ERenderLightFalloff,
  ERenderReflectionMode,
  ERenderReflectionProbeResolution,
  ERenderWaterMode,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { RENDER_LIGHTS_SETTINGS } from "@/core/render/lib/features/lighting/render-lights-choices";
import { describeRenderSetting, describeRenderSettingChoice } from "@/core/render/lib/features/render-setting";
import { RENDER_AMBIENT_OCCLUSION_SETTINGS } from "@/core/render/lib/features/tracing/render-ambient-occlusion-choices";
import { RENDER_REFLECTION_SETTINGS } from "@/core/render/lib/features/tracing/render-reflection-choices";
import { RENDER_WATER_SETTINGS } from "@/core/render/lib/features/world/render-water-choices";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";
import { explainRenderChoice } from "@/core/render/lib/settings/schema/render-setting-field";

const FEATURES: IRenderFeatureSettings = RENDER_PRESETS[ERenderPreset.BASE];

function withWater(mode: ERenderWaterMode): IRenderFeatureSettings {
  return { ...FEATURES, water: { ...FEATURES.water, mode } };
}

describe("describeRenderSetting", () => {
  it("explains a setting as the contract does", () => {
    expect(describeRenderSetting(RENDER_WATER_SETTINGS.isSoft, FEATURES.water, FEATURES)).toBe(
      RENDER_FEATURE_SCHEMA.water.isSoft.about
    );
  });

  it("adds the declaration's note while the other settings call for it", () => {
    const { about } = RENDER_FEATURE_SCHEMA.reflections.isWaterReflected;

    function describeWaterReflection(mode: ERenderWaterMode): string | undefined {
      return describeRenderSetting(RENDER_REFLECTION_SETTINGS.isWaterReflected, FEATURES.reflections, withWater(mode));
    }

    expect(describeWaterReflection(ERenderWaterMode.REFRACTIVE)).toBe(about);

    for (const mode of [ERenderWaterMode.SKY_REFLECTION, ERenderWaterMode.FLAT_COLOR]) {
      expect(describeWaterReflection(mode)).toBe(`${about} Set the water to Refractive to use it.`);
    }
  });

  it("leaves a group of settings undescribed, since its members have their own explanations", () => {
    expect(
      describeRenderSetting(RENDER_AMBIENT_OCCLUSION_SETTINGS.gtao, FEATURES.ambientOcclusion, FEATURES)
    ).toBeUndefined();
  });
});

describe("describeRenderSettingChoice", () => {
  it("leaves out the marks around a formula", () => {
    expect(
      describeRenderSettingChoice(
        RENDER_LIGHTS_SETTINGS.falloff,
        ERenderLightFalloff.PARABOLIC,
        FEATURES.lights,
        FEATURES
      )
    ).toMatch(/^1 - d²\/r² of the distance/);
  });

  it("explains the chosen value rather than the setting", () => {
    expect(
      describeRenderSettingChoice(
        RENDER_REFLECTION_SETTINGS.mode,
        ERenderReflectionMode.CUBE_MAP,
        FEATURES.reflections,
        FEATURES
      )
    ).toBe(explainRenderChoice(RENDER_FEATURE_SCHEMA.reflections.mode, ERenderReflectionMode.CUBE_MAP));
  });

  it("explains the setting before a size, which does not say what it is of", () => {
    expect(
      describeRenderSettingChoice(
        RENDER_REFLECTION_SETTINGS.probe,
        ERenderReflectionProbeResolution.R256,
        FEATURES.reflections,
        FEATURES
      )
    ).toBe(
      "Resolution of the reflection probe, read by rays that hit nothing on screen. " +
        "256 texels a side and 12 MB, for soft reflections."
    );
  });
});
