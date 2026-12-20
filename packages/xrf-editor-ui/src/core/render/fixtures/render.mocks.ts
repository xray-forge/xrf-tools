import {
  ERenderAntialiasing,
  ERenderBackend,
  ERenderDlssAvailability,
  ERenderScale,
  RenderAppliedReport,
  RenderDeviceReport,
  RenderLoadReport,
} from "@xrf/ipc/types/xrf-renderer-contract";

import {
  DEFAULT_RENDER_FEATURE_CHOICE,
  resolveRenderFeatures,
} from "@/core/render/lib/settings/choice/render-feature-choice";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/** What the tool sets every viewport's features to: the default preset's, unless told. */
export function mockRenderFeatures(overrides: Partial<IRenderFeatureSettings> = {}): IRenderFeatureSettings {
  return { ...resolveRenderFeatures(DEFAULT_RENDER_FEATURE_CHOICE), ...overrides };
}

/** The GPU the renderer draws on: a Direct3D 12 one that traces rays and has DLSS whole, unless told. */
export function mockRenderDeviceReport(overrides: Partial<RenderDeviceReport> = {}): RenderDeviceReport {
  return {
    adapter: "Test GPU",
    backend: ERenderBackend.D3D12,
    dlss: ERenderDlssAvailability.AVAILABLE,
    hasRayQueries: true,
    rayReconstruction: ERenderDlssAvailability.AVAILABLE,
    ...overrides,
  };
}

/** How far the renderer has loaded a level: nothing of nothing and no part finished, unless told. */
export function mockRenderLoadReport(overrides: Partial<RenderLoadReport> = {}): RenderLoadReport {
  return {
    bytes: 0,
    durations: { grass: null, lights: null, particles: null, ready: null, sectors: null, spawn: null },
    isReady: false,
    models: 0,
    modelsTotal: 0,
    scene: 0,
    sectors: 0,
    sectorsTotal: 0,
    textures: 0,
    texturesTotal: 0,
    textureBytes: 0,
    ...overrides,
  };
}

/** What the renderer last applied to a viewport: TAA at the native scale and nothing else drawn, unless told. */
export function mockRenderAppliedReport(overrides: Partial<RenderAppliedReport> = {}): RenderAppliedReport {
  return {
    ambientOcclusion: null,
    ambientOcclusionMethod: null,
    antialiasing: ERenderAntialiasing.TAA,
    bloom: null,
    grass: null,
    heightFog: null,
    indirectLight: null,
    isRayReconstructed: false,
    isSkyDebanded: false,
    isWater: false,
    lighting: null,
    lights: null,
    reflections: null,
    renderScale: ERenderScale.NATIVE,
    shadows: null,
    sun: null,
    ...overrides,
  };
}
