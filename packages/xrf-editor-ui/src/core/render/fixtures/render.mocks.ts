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

/**
 * Creates feature settings from the default preset.
 */
export function mockRenderFeatures(overrides: Partial<IRenderFeatureSettings> = {}): IRenderFeatureSettings {
  return { ...resolveRenderFeatures(DEFAULT_RENDER_FEATURE_CHOICE), ...overrides };
}

/**
 * Creates a device report of a Direct3D 12 GPU with ray queries, DLSS and ray reconstruction.
 */
export function mockRenderDeviceReport(overrides: Partial<RenderDeviceReport> = {}): RenderDeviceReport {
  return {
    adapter: "Test GPU",
    backend: ERenderBackend.D3D12,
    dlss: ERenderDlssAvailability.AVAILABLE,
    driver: null,
    hasRayQueries: true,
    rayReconstruction: ERenderDlssAvailability.AVAILABLE,
    ...overrides,
  };
}

/**
 * Creates a load report with nothing loaded.
 */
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

/**
 * Creates an applied report with TAA at the native scale and no other feature.
 */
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
