import { describe, expect, it } from "@jest/globals";
import { ERenderAmbientOcclusionMethod, ERenderAntialiasing } from "@xrf/ipc/types/xrf-renderer-contract";

import {
  DEFAULT_RENDER_FEATURE_CHOICE,
  resolveRenderFeatures,
  toRenderFeatureChoice,
} from "@/core/render/lib/settings/choice/render-feature-choice";
import { ERenderPreset, RENDER_PRESETS } from "@/core/render/lib/settings/choice/render-preset";
import {
  listRenderNumberFieldPaths,
  readRenderFeatureNumber,
  TRenderFeaturePath,
} from "@/core/render/lib/settings/schema/render-feature-path";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";
import { IRenderNumberField } from "@/core/render/lib/settings/schema/render-setting-field";

describe("render presets", () => {
  it("starts a fresh install on Base", () => {
    expect(DEFAULT_RENDER_FEATURE_CHOICE.preset).toBe(ERenderPreset.BASE);
  });

  // A value past a bound would be clamped as soon as it is stored.
  it("sets every feature within the bounds a stored choice is held to", () => {
    for (const preset of Object.values(ERenderPreset)) {
      expect(resolveRenderFeatures(toRenderFeatureChoice({ overrides: RENDER_PRESETS[preset], preset }))).toEqual(
        RENDER_PRESETS[preset]
      );
    }
  });

  // Editing trades looks for responsiveness, so it may go below the range.
  it("sets every rated value of Base and Enhanced within the range it recommends", () => {
    const rated: Array<[IRenderNumberField, TRenderFeaturePath]> = [
      ...listRenderNumberFieldPaths(RENDER_FEATURE_SCHEMA),
    ].filter(([field]) => field.recommended);

    expect(rated.length).toBeGreaterThan(0);

    for (const preset of [ERenderPreset.BASE, ERenderPreset.ENHANCED]) {
      for (const [field, path] of rated) {
        const [low, high] = field.recommended ?? [0, 0];
        const value: number = readRenderFeatureNumber(RENDER_PRESETS[preset], path) ?? Number.NaN;

        expect({ path: path.join("."), preset, within: value >= low && value <= high }).toEqual({
          path: path.join("."),
          preset,
          within: true,
        });
      }
    }
  });

  // Past that end a value costs more for the same picture.
  it("sets no value of a preset past the end measured to be wasted", () => {
    const measured: Array<[IRenderNumberField, TRenderFeaturePath]> = [
      ...listRenderNumberFieldPaths(RENDER_FEATURE_SCHEMA),
    ].filter(([field]) => field.wastedAbove !== undefined);

    expect(measured.length).toBeGreaterThan(0);

    for (const preset of Object.values(ERenderPreset)) {
      for (const [field, path] of measured) {
        const value: number = readRenderFeatureNumber(RENDER_PRESETS[preset], path) ?? Number.NaN;

        expect({ path: path.join("."), preset, value }).toEqual({
          path: path.join("."),
          preset,
          value: Math.min(value, field.wastedAbove ?? value),
        });
      }
    }
  });

  it("draws Enhanced at its best with TAA, short of ray reconstruction and traced occlusion", () => {
    const enhanced = RENDER_PRESETS[ERenderPreset.ENHANCED];

    expect(enhanced.antialiasing).toBe(ERenderAntialiasing.TAA);
    expect(enhanced.upscaling.isRayReconstructed).toBe(false);
    expect(enhanced.ambientOcclusion.method).not.toBe(ERenderAmbientOcclusionMethod.RTAO);
  });
});
