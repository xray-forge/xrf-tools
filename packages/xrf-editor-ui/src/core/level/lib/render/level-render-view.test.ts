import { describe, expect, it } from "@jest/globals";
import {
  ERenderAntialiasing,
  ERenderDebugView,
  ERenderScale,
  ERenderSurfaceColor,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { mockLevelFeatureOptions } from "@/core/level/fixtures/level.mocks";
import { OPENXRAY_LEVEL_CONSOLE_PROFILE } from "@/core/level/lib/console-profile/level-console-profile";
import { DEFAULT_LEVEL_LOD_OPTIONS } from "@/core/level/lib/lod/level-lod-options";
import { ILevelViewOptionsInputs, toLevelViewOptions } from "@/core/level/lib/render/level-render-view";
import { ELevelShading } from "@/core/level/lib/view/level-shading";
import { DEFAULT_LEVEL_VIEW_OPTIONS } from "@/core/level/lib/view/level-view-options";
import { DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS } from "@/core/level/lib/weather/level-sun-shafts-options";
import { mockRenderFeatures } from "@/core/render/fixtures/render.mocks";
import { NATIVE_RENDER_OUTPUT } from "@/core/render/lib/settings/device/render-resolution";

function toInputs(overrides: Partial<ILevelViewOptionsInputs> = {}): ILevelViewOptionsInputs {
  return {
    shading: ELevelShading.FINAL,
    features: mockRenderFeatures(),
    hemiStrength: 0.8,
    lod: DEFAULT_LEVEL_LOD_OPTIONS,
    consoleProfile: OPENXRAY_LEVEL_CONSOLE_PROFILE,
    options: DEFAULT_LEVEL_VIEW_OPTIONS,
    output: NATIVE_RENDER_OUTPUT,
    sunShafts: DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS,
    view: mockLevelFeatureOptions(),
    ...overrides,
  };
}

describe("toLevelViewOptions", () => {
  it("holds the sunshafts to the least density the sun's popover sets", () => {
    const sunShafts = { minimum: 0.25 };

    expect(toLevelViewOptions(toInputs({ sunShafts })).features.sunShafts).toEqual(sunShafts);
  });

  it("keeps the grid of a viewport without a scene", () => {
    expect(toLevelViewOptions(toInputs()).show.isGridVisible).toBe(true);
  });

  it("composites the wall marks while the toolbar shows them", () => {
    expect(toLevelViewOptions(toInputs()).show.isWallmarked).toBe(true);
    expect(
      toLevelViewOptions(toInputs({ options: { ...DEFAULT_LEVEL_VIEW_OPTIONS, isWallmarked: false } })).show
        .isWallmarked
    ).toBe(false);
  });

  it("darkens the ambient by the baked hemisphere only while the toolbar bakes it", () => {
    expect(toLevelViewOptions(toInputs()).features.skyVisibilityStrength).toBe(0.8);
    expect(
      toLevelViewOptions(toInputs({ options: { ...DEFAULT_LEVEL_VIEW_OPTIONS, isBaked: false } })).features
        .skyVisibilityStrength
    ).toBe(0);
  });

  it("narrows the settings' features by the toolbar's toggles", () => {
    const options: RenderViewOptions = toLevelViewOptions(
      toInputs({
        features: mockRenderFeatures({ antialiasing: ERenderAntialiasing.TAA }),
        options: { ...DEFAULT_LEVEL_VIEW_OPTIONS, isAntialiased: false, isGrassy: false, isShadowed: false },
      })
    );

    expect(options.features.antialiasing).toBe(ERenderAntialiasing.NONE);
    expect(options.features.grass.isEnabled).toBe(false);
    expect(options.features.shadows.isEnabled).toBe(false);
  });

  it("draws at the view's own render scale, keeping the settings' sharpening", () => {
    const features = mockRenderFeatures();
    const options: RenderViewOptions = toLevelViewOptions(
      toInputs({ features, view: mockLevelFeatureOptions({ upscaling: { scale: ERenderScale.ULTRA_PERFORMANCE } }) })
    );

    expect(options.output.upscaling).toEqual({ ...features.upscaling, scale: ERenderScale.ULTRA_PERFORMANCE });
    expect(toLevelViewOptions(toInputs({ features })).output.upscaling).toEqual(features.upscaling);
  });

  it("draws at the height the settings ask, and at the console profile's exposure", () => {
    const options: RenderViewOptions = toLevelViewOptions(toInputs({ output: { outputHeight: 1080, outputScale: 1 } }));

    expect(options.output.outputHeight).toBe(1080);
    expect(options.features.exposure).toEqual(OPENXRAY_LEVEL_CONSOLE_PROFILE.exposure);
  });

  it("shows the shading chosen as a surface colour and a picture", () => {
    const shader: RenderViewOptions = toLevelViewOptions(toInputs({ shading: ELevelShading.SHADER }));
    const normal: RenderViewOptions = toLevelViewOptions(toInputs({ shading: ELevelShading.NORMAL }));

    expect([shader.mode.surfaceColor, shader.mode.debugView]).toEqual([
      ERenderSurfaceColor.SHADER,
      ERenderDebugView.FINAL,
    ]);
    expect([normal.mode.surfaceColor, normal.mode.debugView]).toEqual([
      ERenderSurfaceColor.TEXTURED,
      ERenderDebugView.NORMAL,
    ]);
  });
});
