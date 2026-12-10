import { describe, expect, it } from "@jest/globals";
import {
  ERenderAntialiasing,
  ERenderBloomMode,
  ERenderColorSpace,
  ERenderContactShadowMode,
  ERenderDebandingMode,
  ERenderDisplayTransform,
  ERenderFogMode,
  ERenderGlassMode,
  ERenderIndirectLightMode,
  ERenderLightLevel,
  ERenderLightShadowFilter,
  ERenderReflectionMode,
  ERenderVolumetricMode,
  ERenderWaterMode,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { mockLevelFeatureOptions } from "@/core/level/fixtures/level.mocks";
import {
  describeLevelFeatureToggle,
  ILevelFeatureOptions,
  isLevelFeatureSet,
  LEVEL_ANTIALIASING_MODES,
  TLevelFeatureKey,
  toLevelFeatureOptions,
  toLevelFeatureState,
  toLevelFocusDistance,
  toLevelModeFeature,
  toLevelRendererAntialiasing,
  toLevelRendererFeature,
  toLevelRendererFeatures,
  withoutLevelFeatureKeys,
} from "@/core/level/lib/features/level-feature-options";
import { DEFAULT_LEVEL_VIEW_OPTIONS } from "@/core/level/lib/view/level-view-options";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";
import { ERenderResolution } from "@/core/render/lib/settings/device/render-resolution";

const SETTINGS: IRenderFeatureSettings = RENDER_PRESETS[ERenderPreset.BASE];

const VIEW: ILevelFeatureOptions = {
  ...mockLevelFeatureOptions(),
  ambientOcclusion: { radius: 2 },
  grass: { radius: 80 },
  lights: { shadowFilter: ERenderLightShadowFilter.SOFT },
  shadows: { cascades: [20], filter: 0 },
};

const KEYS: ReadonlyArray<TLevelFeatureKey> = ["ambientOcclusion", "grass", "lights", "shadows"];

describe("level feature options", () => {
  it("counts a group as set only where what the view sets draws it otherwise than the settings", () => {
    const view: ILevelFeatureOptions = mockLevelFeatureOptions();

    expect(isLevelFeatureSet("parallax", SETTINGS, view)).toBe(false);
    expect(isLevelFeatureSet("parallax", SETTINGS, { ...view, parallax: { steps: SETTINGS.parallax.steps } })).toBe(
      false
    );
    expect(isLevelFeatureSet("parallax", SETTINGS, { ...view, parallax: { steps: SETTINGS.parallax.steps + 1 } })).toBe(
      true
    );
    expect(isLevelFeatureSet("shadows", SETTINGS, { ...view, shadows: { cascades: SETTINGS.shadows.cascades } })).toBe(
      false
    );
    expect(isLevelFeatureSet("shadows", SETTINGS, VIEW)).toBe(true);
  });

  it("counts a group as set only by what a partial reset would undo, the part it keeps aside", () => {
    const view: ILevelFeatureOptions = { ...mockLevelFeatureOptions(), grass: { radius: 80 } };

    expect(isLevelFeatureSet("grass", SETTINGS, view, { radius: 80 })).toBe(false);
    expect(isLevelFeatureSet("grass", SETTINGS, view, {})).toBe(true);
  });

  it("keeps what a partial reset leaves the view, the values given back dropped", () => {
    expect(
      withoutLevelFeatureKeys({ distance: 200, mode: ERenderWaterMode.REFRACTIVE, steps: 3 }, ["mode", "steps"])
    ).toEqual({ distance: 200 });
    expect(withoutLevelFeatureKeys<{ distance: number }>({}, ["distance"])).toEqual({});
  });

  it("follows the settings by default", () => {
    expect(toLevelRendererAntialiasing(ERenderAntialiasing.SMAA, mockLevelFeatureOptions(), true)).toBe(
      ERenderAntialiasing.SMAA
    );

    for (const key of KEYS) {
      expect(toLevelRendererFeature(key, SETTINGS, mockLevelFeatureOptions(), true)).toEqual(SETTINGS[key]);
    }
  });

  it("smooths with the view's own mode, which can be any but none", () => {
    const view: ILevelFeatureOptions = { ...mockLevelFeatureOptions(), antialiasing: ERenderAntialiasing.FXAA };

    expect(toLevelRendererAntialiasing(ERenderAntialiasing.SMAA, view, true)).toBe(ERenderAntialiasing.FXAA);
    expect(toLevelRendererAntialiasing(ERenderAntialiasing.SMAA, view, false)).toBe(ERenderAntialiasing.NONE);
    expect(LEVEL_ANTIALIASING_MODES).not.toContain(ERenderAntialiasing.NONE);
    expect(LEVEL_ANTIALIASING_MODES).toHaveLength(Object.values(ERenderAntialiasing).length - 1);
  });

  it("cannot smooth what the settings leave unsmoothed", () => {
    const view: ILevelFeatureOptions = { ...mockLevelFeatureOptions(), antialiasing: ERenderAntialiasing.SMAA };

    expect(toLevelRendererAntialiasing(ERenderAntialiasing.NONE, view, true)).toBe(ERenderAntialiasing.NONE);
  });

  it("draws every group with the view's own values over the settings'", () => {
    expect(toLevelRendererFeature("ambientOcclusion", SETTINGS, VIEW, true).radius).toBe(2);
    expect(toLevelRendererFeature("grass", SETTINGS, VIEW, true)).toEqual({ ...SETTINGS.grass, radius: 80 });
    expect(toLevelRendererFeature("lights", SETTINGS, VIEW, true).shadowFilter).toBe(ERenderLightShadowFilter.SOFT);
    expect(toLevelRendererFeature("shadows", SETTINGS, VIEW, true)).toEqual({
      ...SETTINGS.shadows,
      cascades: [20],
      filter: 0,
    });
  });

  it("can turn every group off but not on", () => {
    for (const key of KEYS) {
      const off: IRenderFeatureSettings = { ...SETTINGS, [key]: { ...SETTINGS[key], isEnabled: false } };

      expect(toLevelRendererFeature(key, SETTINGS, VIEW, false).isEnabled).toBe(false);
      expect(toLevelRendererFeature(key, off, VIEW, true).isEnabled).toBe(false);
    }
  });

  it("resolves each group as the toolbar shows it: drawn as on, available as the settings allow", () => {
    const settings: IRenderFeatureSettings = { ...SETTINGS, grass: { ...SETTINGS.grass, isEnabled: false } };

    expect(toLevelFeatureState("grass", settings, VIEW)).toEqual({
      isAvailable: false,
      value: { ...SETTINGS.grass, isEnabled: false, radius: 80 },
    });
    expect(toLevelFeatureState("shadows", settings, VIEW).isAvailable).toBe(true);
    expect(toLevelFeatureState("shadows", settings, VIEW).value.cascades).toEqual([20]);
  });

  it("says a toggle's state, and the settings' own where they keep it off", () => {
    const description = { isAvailable: true, isOn: true, isPlural: true, label: "Shadows", off: "Off", on: "On" };

    expect(describeLevelFeatureToggle(description)).toBe("On");
    expect(describeLevelFeatureToggle({ ...description, isOn: false })).toBe("Off");
    expect(describeLevelFeatureToggle({ ...description, isAvailable: false })).toBe(
      "Shadows are off in Settings, under Rendering"
    );
    expect(describeLevelFeatureToggle({ ...description, isAvailable: false, isPlural: false, label: "Grass" })).toBe(
      "Grass is off in Settings, under Rendering"
    );
  });

  // Stored by an earlier run, which may have known other settings or other bounds.
  it("reads a stored view back as the view set it, held to the renderer's bounds, the rest dropped", () => {
    expect(toLevelFeatureOptions(JSON.parse(JSON.stringify(VIEW)))).toEqual(VIEW);
    expect(
      toLevelFeatureOptions({
        antialiasing: ERenderAntialiasing.NONE,
        grass: { isEnabled: false, radius: 5000 },
        lights: { shadowFilter: "anomaly" },
        lod: { ssaA: 20 },
      })
    ).toEqual({ ...mockLevelFeatureOptions(), grass: { radius: 450 } });
    expect(toLevelFeatureOptions(null)).toEqual(mockLevelFeatureOptions());
  });

  // Every setting the reflections popover writes comes back from storage, not only the four the toolbar opened with.
  it("keeps every reflection setting a view sets", () => {
    const reflections = {
      distance: 80,
      intensity: 1.5,
      isGrassReflected: true,
      isTraced: false,
      probe: "r512",
      reach: 300,
      skyGain: 2,
      traceInterval: 4,
      traceRoughness: 0.4,
      traceSize: "full",
      steps: 64,
      waterSteps: 24,
      isDryTraced: true,
      isRayBudgeted: true,
      isWaterReflected: false,
      isWaterFullyTraced: true,
    };

    expect(toLevelFeatureOptions({ reflections }).reflections).toEqual(reflections);
  });

  it("keeps the water's mode and its strengths, held to their bounds, and drops a mode it does not know", () => {
    expect(
      toLevelFeatureOptions({
        water: { refractive: { softBorder: 0.5, turbidity: 40 }, mode: ERenderWaterMode.REFRACTIVE },
      }).water
    ).toEqual({ refractive: { softBorder: 0.5, turbidity: 10 }, mode: ERenderWaterMode.REFRACTIVE });
    expect(toLevelFeatureOptions({ water: { refractive: { refraction: 1.2 }, mode: "ocean" } }).water).toEqual({
      refractive: { refraction: 1.2 },
    });
  });

  it("keeps the contact shadows' own values, held to their bounds, over the settings' others", () => {
    const view: ILevelFeatureOptions = toLevelFeatureOptions({
      shadows: { contact: { length: 9, mode: ERenderContactShadowMode.CASCADES_ONLY } },
    });

    expect(view.shadows).toEqual({ contact: { length: 4, mode: ERenderContactShadowMode.CASCADES_ONLY } });
    expect(toLevelRendererFeature("shadows", SETTINGS, view, true).contact).toEqual({
      ...SETTINGS.shadows.contact,
      length: 4,
      mode: ERenderContactShadowMode.CASCADES_ONLY,
    });
  });

  it("keeps the cascades' sway updates and swaying cascades, held to their bounds", () => {
    expect(toLevelFeatureOptions({ shadows: { swayCascades: 2, swayRates: [90, 60, 10] } }).shadows).toEqual({
      swayCascades: 2,
      swayRates: [60, 60, 15],
    });
  });

  it("keeps the indirect light's own mode and intensity, held to their bounds, over the settings'", () => {
    const view: ILevelFeatureOptions = toLevelFeatureOptions({
      indirectLight: { intensity: 9, mode: ERenderIndirectLightMode.AMBIENT, steps: 3 },
    });

    expect(view.indirectLight).toEqual({ intensity: 4, mode: ERenderIndirectLightMode.AMBIENT, steps: 3 });
    expect(toLevelModeFeature("indirectLight", SETTINGS, mockLevelFeatureOptions())).toEqual(SETTINGS.indirectLight);
    expect(toLevelModeFeature("indirectLight", SETTINGS, view)).toEqual({
      ...SETTINGS.indirectLight,
      intensity: 4,
      mode: ERenderIndirectLightMode.AMBIENT,
      steps: 3,
    });
    expect(toLevelFeatureOptions({ indirectLight: { mode: "radiosity" } }).indirectLight).toEqual({});
  });

  it("keeps the reflections' own mode and strengths, held to their bounds, over the settings'", () => {
    const view: ILevelFeatureOptions = toLevelFeatureOptions({
      reflections: { distance: 900, intensity: 7, mode: ERenderReflectionMode.CUBE_MAP, steps: 12 },
    });

    expect(view.reflections).toEqual({ distance: 200, intensity: 4, mode: ERenderReflectionMode.CUBE_MAP, steps: 16 });
    expect(toLevelModeFeature("reflections", SETTINGS, mockLevelFeatureOptions())).toEqual(SETTINGS.reflections);
    expect(toLevelModeFeature("reflections", SETTINGS, view)).toEqual({
      ...SETTINGS.reflections,
      distance: 200,
      intensity: 4,
      mode: ERenderReflectionMode.CUBE_MAP,
      steps: 16,
    });
    expect(toLevelFeatureOptions({ reflections: { mode: "raytraced" } }).reflections).toEqual({});
  });

  it("keeps the fog's, the sky debanding's, the glass's and the bloom's own modes and strengths, held to their bounds", () => {
    const view: ILevelFeatureOptions = toLevelFeatureOptions({
      debanding: { mode: ERenderDebandingMode.OFF, passes: 9 },
      mipChainBloom: { lens: 2, mode: ERenderBloomMode.MIP_CHAIN, threshold: 0.5 },
      fog: { density: 9, height: 6, mode: ERenderFogMode.DISTANCE, steps: 3 },
      glass: { blur: 1, mode: ERenderGlassMode.BLENDED, refraction: 5 },
    });

    expect(view.fog).toEqual({ density: 5, height: 6, mode: ERenderFogMode.DISTANCE });
    expect(view.glass).toEqual({ mode: ERenderGlassMode.BLENDED, refraction: 2 });
    expect(toLevelModeFeature("glass", SETTINGS, view)).toEqual({ mode: ERenderGlassMode.BLENDED, refraction: 2 });
    // A value the settings do not take is dropped.
    expect(view.debanding).toEqual({ mode: ERenderDebandingMode.OFF });
    expect(view.mipChainBloom).toEqual({ mode: ERenderBloomMode.MIP_CHAIN, threshold: 1 });
    expect(toLevelModeFeature("fog", SETTINGS, mockLevelFeatureOptions())).toEqual(SETTINGS.fog);
    expect(toLevelModeFeature("fog", SETTINGS, view)).toEqual({
      ...SETTINGS.fog,
      density: 5,
      height: 6,
      mode: ERenderFogMode.DISTANCE,
    });
    expect(toLevelModeFeature("mipChainBloom", SETTINGS, view)).toEqual({
      ...SETTINGS.mipChainBloom,
      mode: ERenderBloomMode.MIP_CHAIN,
      threshold: 1,
    });
    expect(toLevelFeatureOptions({ fog: { mode: "volumetric" } }).fog).toEqual({});
  });

  it("keeps the volumetric lighting's own mode and strengths, held to their bounds", () => {
    const view: ILevelFeatureOptions = toLevelFeatureOptions({
      volumetric: { anisotropy: 2, distance: 10, mode: ERenderVolumetricMode.SHAFTS, steps: 64 },
    });

    expect(view.volumetric).toEqual({ anisotropy: 0.9, distance: 25, mode: ERenderVolumetricMode.SHAFTS });
    expect(toLevelModeFeature("volumetric", SETTINGS, view)).toEqual({
      ...SETTINGS.volumetric,
      anisotropy: 0.9,
      distance: 25,
      mode: ERenderVolumetricMode.SHAFTS,
    });
    expect(toLevelModeFeature("volumetric", SETTINGS, mockLevelFeatureOptions())).toEqual(SETTINGS.volumetric);
    expect(toLevelFeatureOptions({ volumetric: { mode: "froxel" } }).volumetric).toEqual({});
  });

  it("keeps the camera's own effects, held to their bounds, every one off in every preset", () => {
    const view: ILevelFeatureOptions = toLevelFeatureOptions({
      camera: { fStop: 0.5, focusDistance: 12, isDefocused: true, lensFlare: true },
    });

    expect(view.camera).toEqual({ fStop: 1, focusDistance: 12, isDefocused: true });
    expect(toLevelModeFeature("camera", SETTINGS, view)).toEqual({
      ...SETTINGS.camera,
      fStop: 1,
      focusDistance: 12,
      isDefocused: true,
    });

    for (const preset of Object.values(ERenderPreset)) {
      const { isAberrated, isDefocused, isGrained, isMotionBlurred, isVignetted } = RENDER_PRESETS[preset].camera;

      expect([isAberrated, isDefocused, isGrained, isMotionBlurred, isVignetted]).toEqual([
        false,
        false,
        false,
        false,
        false,
      ]);
    }
  });

  it("focuses where a pick met the level, to a centimetre, within the distances the renderer takes", () => {
    expect(toLevelFocusDistance(12.345)).toBe(12.35);
    expect(toLevelFocusDistance(0.01)).toBe(0.1);
    expect(toLevelFocusDistance(5000)).toBe(2000);
  });

  it("keeps a view's own output resolution and scale, dropping either that the settings do not offer", () => {
    expect(toLevelFeatureOptions({ output: { resolution: "1440", scale: 1.5 } }).output).toEqual({
      resolution: ERenderResolution.HEIGHT_1440,
      scale: 1.5,
    });
    expect(toLevelFeatureOptions({ output: { resolution: "900", scale: 3 } }).output).toEqual({});
  });

  it("lights with the view's own colour space over the settings', and keeps only one the renderer knows", () => {
    const physical: ILevelFeatureOptions = mockLevelFeatureOptions({ colorSpace: ERenderColorSpace.LINEAR });

    expect(toLevelRendererFeatures(SETTINGS, mockLevelFeatureOptions(), DEFAULT_LEVEL_VIEW_OPTIONS).colorSpace).toBe(
      SETTINGS.colorSpace
    );
    expect(toLevelRendererFeatures(SETTINGS, physical, DEFAULT_LEVEL_VIEW_OPTIONS).colorSpace).toBe(
      ERenderColorSpace.LINEAR
    );
    expect(toLevelFeatureOptions({ colorSpace: "linear" }).colorSpace).toBe(ERenderColorSpace.LINEAR);
    expect(toLevelFeatureOptions({ colorSpace: "candle" }).colorSpace).toBeNull();
  });

  it("brings the frame to the display with the view's own transform over the settings', and keeps only one the renderer knows", () => {
    const neutral: ILevelFeatureOptions = mockLevelFeatureOptions({
      displayTransform: ERenderDisplayTransform.PBR_NEUTRAL,
    });

    expect(
      toLevelRendererFeatures(SETTINGS, mockLevelFeatureOptions(), DEFAULT_LEVEL_VIEW_OPTIONS).displayTransform
    ).toBe(SETTINGS.displayTransform);
    expect(toLevelRendererFeatures(SETTINGS, neutral, DEFAULT_LEVEL_VIEW_OPTIONS).displayTransform).toBe(
      ERenderDisplayTransform.PBR_NEUTRAL
    );
    expect(toLevelFeatureOptions({ displayTransform: "agx" }).displayTransform).toBe(ERenderDisplayTransform.AGX);
    expect(toLevelFeatureOptions({ displayTransform: "filmic" }).displayTransform).toBeNull();
  });

  it("stands linear lighting at the view's own level and sun tint over the settings', held to the renderer's bounds", () => {
    const world: ILevelFeatureOptions = mockLevelFeatureOptions({
      lightLevel: ERenderLightLevel.PHYSICAL,
      sunTint: 0.25,
    });
    const followed: IRenderFeatureSettings = toLevelRendererFeatures(
      SETTINGS,
      mockLevelFeatureOptions(),
      DEFAULT_LEVEL_VIEW_OPTIONS
    );

    expect(followed.lightLevel).toBe(SETTINGS.lightLevel);
    expect(followed.sunTint).toBe(SETTINGS.sunTint);
    expect(toLevelRendererFeatures(SETTINGS, world, DEFAULT_LEVEL_VIEW_OPTIONS)).toMatchObject({
      lightLevel: ERenderLightLevel.PHYSICAL,
      sunTint: 0.25,
    });
    expect(toLevelFeatureOptions({ lightLevel: "physical", sunTint: 3 })).toMatchObject({
      lightLevel: ERenderLightLevel.PHYSICAL,
      sunTint: 1,
    });
    expect(toLevelFeatureOptions({ lightLevel: "moonlit" }).lightLevel).toBeNull();
    expect(toLevelFeatureOptions({}).sunTint).toBeNull();
  });
});
