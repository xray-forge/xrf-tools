// Auto-generated rust bindings. Do not edit it manually.

import { RenderGpu } from "#/types/xrf-renderer-core";
import { SettingNode } from "#/types/xrf-setting-schema";

/** The look an object is captured in until another is chosen. */
export const RENDER_DEFAULT_OBJECT_LOOK: RenderObjectLook = {
  ambientColor: [1.0, 1.0, 1.0],
  ambientIntensity: 0.8,
  bounce: 1.0,
  colorSpace: "linear",
  contrast: 1.0,
  displayTransform: "agx",
  fill: { angle: 180.0, color: [1.0, 1.0, 1.0], elevation: 30.0, intensity: 0.0 },
  glow: 1.0,
  key: { angle: 125.0, color: [1.0, 1.0, 1.0], elevation: 36.0, intensity: 1.5 },
  occlusionRadius: 0.06,
  occlusionStrength: 1.0,
  reflections: 1.0,
  rim: { angle: -35.0, color: [1.0, 1.0, 1.0], elevation: 5.0, intensity: 1.8 },
  saturation: 1.0,
  sharpness: 0.0,
};

/** What every viewport draws with until the settings set it. */
export const RENDER_DEFAULT_SETTINGS: RenderSettings = {
  backend: null,
  frameRate: { backgroundLimit: null, isVsync: true, limit: null },
  gpu: null,
  graph: { isCulling: true, isGrouping: true, isMerging: true, isPooling: true },
  isGpuTimed: false,
  lowLatency: "off",
  streamingPools: { geometry: null, textures: null },
  textureFiltering: "anisotropic8",
  textureLod: 0,
  threadAffinity: "auto",
  timeSliceBudget: 0.5,
};

/**
 * GPU milliseconds a frame gives the work drawn once in so many frames that may wait, unless the settings say
 * otherwise.
 */
export const RENDER_DEFAULT_TIME_SLICE_BUDGET: number = 0.5;

/**
 * Each feature as a view draws it until the settings set it: the engine's own, with each technique's strengths
 * for when each is drawn.
 */
export const RENDER_DEFAULT_VIEW_FEATURES: RenderViewFeatures = {
  ambientOcclusion: {
    gtao: { slices: 3, steps: 3 },
    isEnabled: true,
    method: "gtao",
    radius: 1.0,
    rtao: { rays: 4 },
    strength: 1.0,
    vbao: { accumulation: 8, bounce: 1.0, slices: 1, steps: 8, thickness: 0.25 },
  },
  antialiasing: "none",
  bloom: { isEnabled: false, radius: 3.0, strength: 0.7, threshold: 0.00001 },
  camera: {
    aberrationStrength: 0.5,
    fStop: 2.8,
    focusDistance: 10.0,
    grainSize: 1.6,
    grainStrength: 0.3,
    isAberrated: false,
    isDefocused: false,
    isGrained: false,
    isMotionBlurred: false,
    isVignetted: false,
    motionLimit: 0.04,
    sensorHeight: 24.0,
    shutter: 0.5,
    vignetteStrength: 0.5,
  },
  colorSpace: "gamma",
  corrections: { exposure: 1.0, gamma: 1.0, grading: [0.0, 0.0, 0.0], saturation: 1.0 },
  debanding: { mode: "off" },
  displayTransform: "engine",
  exposure: { adaptation: 1.0, amount: 0.7, compensation: 0.0, isEnabled: true, lowLuminance: 0.0001, middleGray: 1.0 },
  fog: { colour: "blend", density: 0.4, height: 8.0, mode: "distance", scattering: 0.0, skyFade: 0.75, sunColor: 0.1 },
  glass: { mode: "blended", refraction: 1.0 },
  grading: { contrast: 1.0, saturation: 1.0 },
  grass: {
    bending: { horizontal: 1.0, isCameraBending: true, isEnabled: true, radius: 1.0, vertical: 1.0 },
    density: 0.6,
    foliage: {
      grassPush: 1.5,
      grassSpeed: 9.5,
      grassTurbulence: 1.4,
      grassWave: 0.4,
      gustSpacing: 24.0,
      gusts: 0.0,
      minSpeed: 0.1,
      mode: "sway",
      shadowStrength: 0.8,
      sssColor: 0.75,
      sssIntensity: 0.6,
      treesBend: 0.5,
      treesSpeed: 11.0,
      treesTrunk: 0.15,
    },
    height: 1.0,
    isAligned: false,
    isEnabled: true,
    isShadowed: false,
    radius: 49.0,
    shadowCascades: 0,
    shadowRadius: 50.0,
    shadowStrength: 0.7,
    slopeLimit: 90.0,
  },
  hemiStrength: 1.0,
  indirectLight: { intensity: 1.0, mode: "ambient", radius: 3.0, steps: 2 },
  isDepthPrepassed: false,
  isOcclusionCulled: true,
  lightLevel: "authored",
  lightScales: { ambient: 1.0, hemi: 1.0, sun: 1.0 },
  lights: {
    falloff: "physical",
    isEnabled: true,
    isLevelLights: false,
    isShadowed: true,
    isVolumetric: true,
    shadowFilter: "engine",
    shaftStrength: 1.0,
    shafts: "engine",
  },
  lod: {
    geometryLod: 0.75,
    isImpostors: true,
    ssaA: 64.0,
    ssaB: 48.0,
    ssaDiscard: 3.5,
    ssaGlodEnd: 64.0,
    ssaGlodStart: 256.0,
  },
  mipChainBloom: { blur: 3.0, exposure: 3.0, mode: "separable", sky: 0.6, threshold: 5.0, vibrance: 1.0 },
  parallax: {
    blending: 0.5,
    cavity: 1.0,
    height: 0.02,
    isRefined: true,
    isSteep: true,
    mode: "steep",
    range: 60.0,
    shadow: 1.0,
    steps: 8,
    surfaceHeight: 0.02,
    surfaceRange: 60.0,
  },
  rain: {
    distance: 300.0,
    dropSquare: 30.0,
    drops: "streaks",
    isReliefFlooded: true,
    mode: "wetSurfaces",
    pace: 1.0,
    puddles: 0.5,
    reflectivity: 0.4,
    ringDistance: 75.0,
    ringSize: 1.0,
    ringStrength: 1.0,
    ripples: 1.0,
  },
  reflections: {
    distance: 150.0,
    intensity: 1.0,
    isDryTraced: false,
    isRayBudgeted: true,
    isTraced: false,
    isWaterFullyTraced: true,
    isWaterReflected: true,
    mode: "cubeMap",
    probe: "r512",
    reach: 300.0,
    skyGain: 1.25,
    steps: 96,
    traceInterval: 2,
    traceRoughness: 0.6,
    traceSize: "half",
    waterSteps: 16,
  },
  shadows: {
    bias: 1.5,
    blend: 0.25,
    cascades: [20.0, 40.0, 160.0, 480.0],
    contact: {
      intensity: 1.0,
      isFullResolution: false,
      length: 0.6,
      lights: 4,
      mode: "cascadesOnly",
      steps: 16,
      thickness: 0.1,
    },
    filter: 2,
    isEnabled: true,
    isStaggered: true,
    resolution: 2048,
    swayCascades: 4,
    swayRates: [30.0, 30.0, 15.0, 15.0],
  },
  sunShafts: { minimum: 0.0, steps: 30 },
  sunTint: 0.0,
  terrain: { rotation: 0.0, scale: 2.0, sharpness: 7.0, tiling: "engine" },
  tonemap: "combine",
  volumetric: { anisotropy: 0.25, distance: 120.0, intensity: 1.0, mode: "shafts" },
  water: {
    distortion: 0.05,
    isDistorted: true,
    isEnabled: true,
    isSoft: true,
    mode: "skyReflection",
    reflection: 1.0,
    refractive: {
      blurNoise: 1.0,
      calmFlow: 0.2,
      caustics: 0.05,
      flow: 1.0,
      parallaxHeight: 0.05,
      reflectionBlur: 0.8,
      reflectivity: 0.8,
      refraction: 0.6,
      ripples: 0.5,
      softBorder: 0.05,
      specular: 6.0,
      turbidity: 3.0,
      variation: 0.75,
      vibrance: 1.0,
    },
    ripple: 1.0,
    waveHeight: 0.017,
    waveSpeed: 25.0,
  },
};

/** What a view's frame is resolved at and upscaled by until the settings set it. */
export const RENDER_DEFAULT_VIEW_OUTPUT: RenderViewOutput = {
  outputHeight: null,
  outputScale: 1.0,
  upscaling: {
    dlssPreset: "default",
    isRayReconstructed: false,
    rayReconstructionPreset: "default",
    scale: "native",
    sharpening: 0.1,
  },
};

/**
 * Every setting a tool chooses its viewports' features by, what it takes and between which bounds: the view's
 * features the settings set, the output's upscaling, and the settings a preset chooses of those every viewport shares
 * (`RenderSettings::describe_preset`), never the device's.
 */
export const RENDER_FEATURE_SCHEMA: SettingNode = {
  ambientOcclusion: {
    gtao: {
      slices: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 9.0,
        min: 1.0,
        none: null,
        recommended: [2.0, 6.0],
        wastedAbove: 6.0,
      },
      steps: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 6.0,
        min: 1.0,
        none: null,
        recommended: [2.0, 4.0],
        wastedAbove: null,
      },
    },
    isEnabled: { isTuning: false, kind: "flag", none: null },
    method: { isTuning: false, kind: "choice", none: null, values: ["gtao", "vbao", "rtao"] },
    radius: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 8.0,
      min: 0.1,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    rtao: {
      rays: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 8.0,
        min: 1.0,
        none: null,
        recommended: [2.0, 8.0],
        wastedAbove: 4.0,
      },
    },
    strength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    vbao: {
      accumulation: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 32.0,
        min: 1.0,
        none: null,
        recommended: [4.0, 16.0],
        wastedAbove: null,
      },
      bounce: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      slices: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 4.0,
        min: 1.0,
        none: null,
        recommended: [1.0, 2.0],
        wastedAbove: 2.0,
      },
      steps: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 16.0,
        min: 2.0,
        none: null,
        recommended: [4.0, 12.0],
        wastedAbove: 12.0,
      },
      thickness: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 2.0,
        min: 0.01,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
    },
  },
  antialiasing: { isTuning: false, kind: "choice", none: null, values: ["none", "fxaa", "smaa", "taa", "fsr", "dlss"] },
  bloom: {
    isEnabled: { isTuning: true, kind: "flag", none: null },
    radius: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 7.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    strength: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 2.0,
      min: 0.05,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    threshold: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  camera: {
    aberrationStrength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    fStop: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 22.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    focusDistance: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2000.0,
      min: 0.1,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    grainSize: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    grainStrength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isAberrated: { isTuning: false, kind: "flag", none: null },
    isDefocused: { isTuning: false, kind: "flag", none: null },
    isGrained: { isTuning: false, kind: "flag", none: null },
    isMotionBlurred: { isTuning: false, kind: "flag", none: null },
    isVignetted: { isTuning: false, kind: "flag", none: null },
    motionLimit: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.2,
      min: 0.005,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    sensorHeight: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 56.0,
      min: 4.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    shutter: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    vignetteStrength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  colorSpace: { isTuning: false, kind: "choice", none: null, values: ["gamma", "linear"] },
  corrections: {
    exposure: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 4.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    gamma: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 2.2,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    grading: { isTuning: true, kind: "list", least: 3, max: 1.0, min: 0.0, most: 3, none: null },
    saturation: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  debanding: { mode: { isTuning: false, kind: "choice", none: null, values: ["off", "smoothed"] } },
  displayTransform: { isTuning: false, kind: "choice", none: null, values: ["engine", "agx", "pbrNeutral"] },
  exposure: {
    adaptation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 10.0,
      min: 0.01,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    amount: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    compensation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 6.0,
      min: -6.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isEnabled: { isTuning: false, kind: "flag", none: null },
    lowLuminance: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0001,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    middleGray: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  fog: {
    colour: { isTuning: false, kind: "choice", none: null, values: ["weather", "blend", "sky"] },
    density: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 5.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    height: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 20.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: { isTuning: false, kind: "choice", none: null, values: ["distance", "height"] },
    scattering: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    skyFade: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.95,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    sunColor: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  glass: {
    mode: { isTuning: false, kind: "choice", none: null, values: ["blended", "refractive"] },
    refraction: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  grading: {
    contrast: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    saturation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  grass: {
    bending: {
      horizontal: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      isCameraBending: { isTuning: false, kind: "flag", none: null },
      isEnabled: { isTuning: false, kind: "flag", none: null },
      radius: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      vertical: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
    },
    density: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.99,
      min: 0.2,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    foliage: {
      grassPush: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      grassSpeed: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 20.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      grassTurbulence: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      grassWave: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      gustSpacing: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 100.0,
        min: 4.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      gusts: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      minSpeed: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      mode: { isTuning: false, kind: "choice", none: null, values: ["sway", "flowField"] },
      shadowStrength: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      sssColor: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      sssIntensity: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      treesBend: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      treesSpeed: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 20.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      treesTrunk: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
    },
    height: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isAligned: { isTuning: false, kind: "flag", none: null },
    isEnabled: { isTuning: false, kind: "flag", none: null },
    isShadowed: { isTuning: false, kind: "flag", none: null },
    radius: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 450.0,
      min: 49.0,
      none: null,
      recommended: null,
      wastedAbove: 300.0,
    },
    shadowCascades: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: [0.0, 3.0],
      wastedAbove: 3.0,
    },
    shadowRadius: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 150.0,
      min: 5.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    shadowStrength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    slopeLimit: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 90.0,
      min: 10.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  hemiStrength: {
    isInteger: false,
    isTuning: true,
    kind: "number",
    max: 1.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  indirectLight: {
    intensity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: { isTuning: false, kind: "choice", none: null, values: ["ambient", "screenSpace"] },
    radius: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 8.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    steps: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 8.0,
      min: 1.0,
      none: null,
      recommended: [2.0, 4.0],
      wastedAbove: 4.0,
    },
  },
  isDepthPrepassed: { isTuning: false, kind: "flag", none: null },
  isOcclusionCulled: { isTuning: false, kind: "flag", none: null },
  lightLevel: { isTuning: false, kind: "choice", none: null, values: ["authored", "anchored", "physical"] },
  lightScales: {
    ambient: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 3.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    hemi: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 3.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    sun: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 3.0,
      min: -1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  lights: {
    falloff: { isTuning: false, kind: "choice", none: null, values: ["physical", "engine"] },
    isEnabled: { isTuning: false, kind: "flag", none: null },
    isLevelLights: { isTuning: false, kind: "flag", none: null },
    isShadowed: { isTuning: false, kind: "flag", none: null },
    isVolumetric: { isTuning: false, kind: "flag", none: null },
    shadowFilter: { isTuning: false, kind: "choice", none: null, values: ["engine", "soft"] },
    shaftStrength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    shafts: { isTuning: false, kind: "choice", none: null, values: ["engine", "shadowed"] },
  },
  lod: {
    geometryLod: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.1,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isImpostors: { isTuning: false, kind: "flag", none: null },
    ssaA: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 96.0,
      min: 16.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ssaB: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 64.0,
      min: 16.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ssaDiscard: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 10.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ssaGlodEnd: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 96.0,
      min: 16.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ssaGlodStart: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 512.0,
      min: 128.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  mipChainBloom: {
    blur: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 5.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    exposure: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: { isTuning: false, kind: "choice", none: null, values: ["separable", "mipChain"] },
    sky: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 10.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    threshold: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 10.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    vibrance: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 10.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  parallax: {
    blending: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    cavity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    height: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.2,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isRefined: { isTuning: false, kind: "flag", none: null },
    isSteep: { isTuning: false, kind: "flag", none: null },
    mode: { isTuning: false, kind: "choice", none: null, values: ["steep", "occlusion"] },
    range: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    shadow: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    steps: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 64.0,
      min: 1.0,
      none: null,
      recommended: [8.0, 32.0],
      wastedAbove: null,
    },
    surfaceHeight: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.1,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    surfaceRange: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  rain: {
    distance: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 450.0,
      min: 30.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    dropSquare: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 150.0,
      min: 5.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    drops: { isTuning: false, kind: "choice", none: null, values: ["streaks", "refractiveDrops"] },
    isReliefFlooded: { isTuning: false, kind: "flag", none: null },
    mode: { isTuning: false, kind: "choice", none: null, values: ["wetSurfaces", "puddles"] },
    pace: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    puddles: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    reflectivity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ringDistance: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 300.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ringSize: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ringStrength: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 3.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    ripples: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  reflections: {
    distance: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 200.0,
      min: 5.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    intensity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isDryTraced: { isTuning: false, kind: "flag", none: null },
    isRayBudgeted: { isTuning: false, kind: "flag", none: null },
    isTraced: { isTuning: false, kind: "flag", none: null },
    isWaterFullyTraced: { isTuning: false, kind: "flag", none: null },
    isWaterReflected: { isTuning: false, kind: "flag", none: null },
    mode: { isTuning: false, kind: "choice", none: null, values: ["cubeMap", "screenSpace"] },
    probe: { isTuning: false, kind: "choice", none: null, values: ["r256", "r512", "r1024"] },
    reach: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 1000.0,
      min: 25.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    skyGain: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 3.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    steps: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 128.0,
      min: 16.0,
      none: null,
      recommended: [32.0, 128.0],
      wastedAbove: 96.0,
    },
    traceInterval: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 8.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    traceRoughness: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.2,
      none: null,
      recommended: [0.4, 0.7],
      wastedAbove: null,
    },
    traceSize: { isTuning: false, kind: "choice", none: null, values: ["half", "full"] },
    waterSteps: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 32.0,
      min: 8.0,
      none: null,
      recommended: [12.0, 24.0],
      wastedAbove: 24.0,
    },
  },
  shadows: {
    bias: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 5.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    blend: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.4,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    cascades: { isTuning: false, kind: "list", least: 1, max: 2000.0, min: 1.0, most: 4, none: null },
    contact: {
      intensity: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      isFullResolution: { isTuning: false, kind: "flag", none: null },
      length: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 4.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      lights: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 8.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      mode: { isTuning: false, kind: "choice", none: null, values: ["cascadesOnly", "screenSpace"] },
      steps: {
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 64.0,
        min: 4.0,
        none: null,
        recommended: [8.0, 32.0],
        wastedAbove: 32.0,
      },
      thickness: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.01,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
    },
    filter: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 3.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isEnabled: { isTuning: false, kind: "flag", none: null },
    isStaggered: { isTuning: false, kind: "flag", none: null },
    resolution: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 8192.0,
      min: 256.0,
      none: null,
      recommended: [1024.0, 4096.0],
      wastedAbove: null,
    },
    swayCascades: {
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    swayRates: { isTuning: false, kind: "list", least: 1, max: 60.0, min: 15.0, most: 4, none: null },
  },
  sunShafts: {
    minimum: {
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 0.5,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    steps: {
      isInteger: true,
      isTuning: true,
      kind: "number",
      max: 64.0,
      min: 8.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  sunTint: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 1.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  terrain: {
    rotation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    scale: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 8.0,
      min: 0.25,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    sharpness: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 32.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    tiling: { isTuning: false, kind: "choice", none: null, values: ["engine", "hexTiling"] },
  },
  textureFiltering: {
    isTuning: false,
    kind: "choice",
    none: null,
    values: ["trilinear", "anisotropic2", "anisotropic4", "anisotropic8", "anisotropic16"],
  },
  textureLod: {
    isInteger: true,
    isTuning: false,
    kind: "number",
    max: 4.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  tonemap: { isTuning: false, kind: "choice", none: null, values: ["combine", "output"] },
  upscaling: {
    dlssPreset: { isTuning: false, kind: "choice", none: null, values: ["default", "j", "k", "l", "m"] },
    isRayReconstructed: { isTuning: false, kind: "flag", none: null },
    rayReconstructionPreset: { isTuning: false, kind: "choice", none: null, values: ["default", "d", "e", "f"] },
    scale: {
      isTuning: false,
      kind: "choice",
      none: null,
      values: ["native", "ultraQuality", "quality", "balanced", "performance", "ultraPerformance"],
    },
    sharpening: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: [0.0, 0.5],
      wastedAbove: null,
    },
  },
  volumetric: {
    anisotropy: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.9,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    distance: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 300.0,
      min: 25.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    intensity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: { isTuning: false, kind: "choice", none: null, values: ["shafts", "froxels"] },
  },
  water: {
    distortion: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.2,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isDistorted: { isTuning: false, kind: "flag", none: null },
    isEnabled: { isTuning: false, kind: "flag", none: null },
    isSoft: { isTuning: false, kind: "flag", none: null },
    mode: { isTuning: false, kind: "choice", none: null, values: ["skyReflection", "refractive"] },
    reflection: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    refractive: {
      blurNoise: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      calmFlow: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      caustics: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      flow: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 2.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      parallaxHeight: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 0.1,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      reflectionBlur: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      reflectivity: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      refraction: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 2.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      ripples: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      softBorder: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      specular: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 10.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      turbidity: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 10.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      variation: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      vibrance: {
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
    },
    ripple: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    waveHeight: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.2,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    waveSpeed: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
};

/**
 * Every helper icon in the atlas's order, row by row and left to right, with the Material icon each is drawn from,
 * which the page's kind rows show too.
 */
export const RENDER_HELPER_ICONS: Array<RenderHelperIconEntry> = [
  { icon: "light", material: "Lightbulb" },
  { icon: "sound", material: "VolumeUp" },
  { icon: "particles", material: "AutoAwesome" },
  { icon: "actorStart", material: "Flag" },
  { icon: "stalker", material: "Person" },
  { icon: "creature", material: "Pets" },
  { icon: "trader", material: "Storefront" },
  { icon: "squad", material: "Groups" },
  { icon: "smartCover", material: "Shield" },
  { icon: "patrolPoint", material: "Place" },
  { icon: "graphPoint", material: "Hub" },
  { icon: "respawnPoint", material: "RestartAlt" },
  { icon: "spawnPoint", material: "MyLocation" },
];

/** Map pixels a level map spans on a side at most. */
export const RENDER_MAP_MOST_PIXELS: number = 16384;

/** Times over a level map's tile is drawn at most. */
export const RENDER_MAP_MOST_SUPERSAMPLING: number = 4;

/** Map pixels a level map's tile spans on a side at most. */
export const RENDER_MAP_TILE: number = 2048;

/** Map pixels a level map's tile is drawn past each side, as far as the screen-space passes gather around a pixel. */
export const RENDER_MAP_TILE_MARGIN: number = 64;

/** Frames VBAO accumulates over at most. */
export const RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION: number = 32;

/** Local lights a pixel marches contact shadows towards at most: the lights' shader keeps their weights in an array. */
export const RENDER_MAX_CONTACT_SHADOW_LIGHTS: number = 8;

/** Cascades the sun's shadow can be cut into at most: the sun reads their texels from one `vec4`. */
export const RENDER_MAX_SHADOW_CASCADES: number = 4;

/** Texels the sun's shadow filter reaches each way at most: the widest the sun's pass has a pipeline for. */
export const RENDER_MAX_SHADOW_FILTER: number = 3;

/** Frames an object's shading gathers over before its picture is kept, where nothing asks for another number. */
export const RENDER_OBJECT_DEFAULT_SETTLE_FRAMES: number = 8;

/** Times over an object's picture is drawn where nothing asks for another number: edges past this look the same. */
export const RENDER_OBJECT_DEFAULT_SUPERSAMPLING: number = 4;

/** How an object's textures are sampled where nothing asks for another way: the sharpest, as its picture is drawn once. */
export const RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING = "anisotropic16" as const;

/** Everything a captured object's look holds, what it takes and between which bounds. */
export const RENDER_OBJECT_LOOK_SCHEMA: SettingNode = {
  ambientColor: { isTuning: false, kind: "list", least: 3, max: 1.0, min: 0.0, most: 3, none: null },
  ambientIntensity: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 4.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  bounce: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 4.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  colorSpace: { isTuning: false, kind: "choice", none: null, values: ["gamma", "linear"] },
  contrast: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 2.0,
    min: 0.5,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  displayTransform: { isTuning: false, kind: "choice", none: null, values: ["engine", "agx", "pbrNeutral"] },
  fill: {
    angle: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 180.0,
      min: -180.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    color: { isTuning: false, kind: "list", least: 3, max: 1.0, min: 0.0, most: 3, none: null },
    elevation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 90.0,
      min: -90.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    intensity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 12.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  glow: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 8.0,
    min: 1.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  key: {
    angle: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 180.0,
      min: -180.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    color: { isTuning: false, kind: "list", least: 3, max: 1.0, min: 0.0, most: 3, none: null },
    elevation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 90.0,
      min: -90.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    intensity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 12.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  occlusionRadius: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 0.3,
    min: 0.01,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  occlusionStrength: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 2.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  reflections: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 3.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  rim: {
    angle: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 180.0,
      min: -180.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    color: { isTuning: false, kind: "list", least: 3, max: 1.0, min: 0.0, most: 3, none: null },
    elevation: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 90.0,
      min: -90.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    intensity: {
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 12.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  saturation: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 2.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  sharpness: {
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 1.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
};

/** Metres a second of the strongest wind, at which what a wind drives is at its most. */
export const RENDER_STRONGEST_WIND: number = 20.0;

/** GTAO's search: the slices it turns about a pixel and the steps it takes each way along each. */
export type RenderAmbientOcclusionGtaoSettings = {
  slices: number;
  steps: number;
};

/** How the screen's ambient occlusion is searched. */
export enum ERenderAmbientOcclusionMethod {
  /** GTAO as XeGTAO computes it: everything the depth shows taken to reach infinitely behind it. */
  GTAO = "gtao",
  /** VBAO, visibility-bitmask ambient occlusion: every occluder a thickness deep, so light passes behind thin things. */
  VBAO = "vbao",
  /**
   * RTAO: short rays from each point traced against the level's geometry by hardware ray query, so what is off screen
   * or hidden behind something nearer occludes too; VBAO searches in its place on a GPU that traces no rays.
   */
  RTAO = "rtao",
}

/** Every `ERenderAmbientOcclusionMethod` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderAmbientOcclusionMethod = `${ERenderAmbientOcclusionMethod}`;

/** RTAO's trace: the rays each point casts a frame. */
export type RenderAmbientOcclusionRtaoSettings = {
  rays: number;
};

/**
 * Ambient occlusion from the depth of the frame at half resolution: it darkens the hemisphere and ambient light over
 * the baked hemisphere occlusion, as the engine's SSAO does. The radius and strength are every method's; each method
 * has its own search.
 */
export type RenderAmbientOcclusionSettings = {
  isEnabled: boolean;
  /**
   * GTAO's horizons, VBAO's visibility bitmask, which `vbao` shapes, or RTAO's traced rays, accumulated and filtered
   * as VBAO's search is.
   */
  method: RenderAmbientOcclusionMethod;
  /** Metres around a point that what stands there occludes it from. */
  radius: number | null;
  /** How dark the occlusion goes: one the method's own curve, zero none, two its square. */
  strength: number | null;
  gtao: RenderAmbientOcclusionGtaoSettings;
  vbao: RenderAmbientOcclusionVbaoSettings;
  rtao: RenderAmbientOcclusionRtaoSettings;
};

/**
 * VBAO's search and strengths: the slices it turns about a pixel and the steps along each, how deep an occluder is
 * taken to be, how much light bounces back off a surface into its own creases, and over how many frames it is
 * gathered.
 */
export type RenderAmbientOcclusionVbaoSettings = {
  slices: number;
  steps: number;
  /** Metres behind what the depth shows that it is taken to be solid: light passes behind anything thinner. */
  thickness: number | null;
  /** How much of the light a surface's colour bounces between the sides of its creases comes back, one all of it. */
  bounce: number | null;
  /** Frames each pixel's occlusion is averaged over at most; one gathers none, its noise then holding still. */
  accumulation: number;
};

/** How a viewport's finished frame has its edges smoothed. */
export enum ERenderAntialiasing {
  /** Every edge as drawn. */
  NONE = "none",
  /** One pass over the drawn frame's edges, softest and cheapest. */
  FXAA = "fxaa",
  /** Three passes over the drawn frame's edges, crisp and stable. */
  SMAA = "smaa",
  /** Temporal: every frame's samples jittered within the pixel and resolved with the frames before. */
  TAA = "taa",
  /**
   * FSR 3.1: AMD's temporal upscaler, temporal as TAA with each surface's motion, disocclusion, shading change,
   * reactivity and thin-feature locks.
   */
  FSR = "fsr",
  /** DLSS: NVIDIA's learned temporal upscaler, on an RTX GPU; FSR where the GPU has none. */
  DLSS = "dlss",
}

/** Every `ERenderAntialiasing` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderAntialiasing = `${ERenderAntialiasing}`;

/** Distance fog as drawn. */
export type RenderAppliedFog = {
  color: [number | null, number | null, number | null];
  /** Metres to where it is total, or the far plane where that is nearer. */
  distance: number | null;
  /** How near the camera it starts, a share of its distance. */
  density: number | null;
};

/** The grass as planted. */
export type RenderAppliedGrass = {
  /** Metres around the camera it is planted to, in whole slots. */
  radius: number | null;
  /** How far apart a slot's candidates stand, held to the engine's bounds. */
  density: number | null;
  height: number | null;
  /** Tufts the lists hold at most. */
  tufts: number;
  /** Tufts the radius and density would plant: more than `tufts` where a GPU buffer cannot hold them all. */
  wanted: number;
};

/** The height fog as drawn. */
export type RenderAppliedHeightFog = {
  /** Metres either side of the world's zero height the height fog rises over. */
  height: number | null;
  /** How much thicker the distance fog grows where the height fog is whole. */
  density: number | null;
  /** How far it takes the sun's colour facing the sun. */
  sunColor: number | null;
  /** How readily the frame's bright parts are blurred into it, zero where nothing is scattered. */
  scattering: number | null;
  /** The share of the height fog the camera sees where it stands: none indoors, whole outdoors. */
  indoorShare: number | null;
};

/** The screen-space indirect light as gathered. */
export type RenderAppliedIndirectLight = {
  /** How much of the bounced light is added. */
  intensity: number | null;
  /** Whether VBAO's own search gathers it, rather than a search of its own. */
  isShared: boolean;
};

/** What the weather lights a scene with now, its keyframes blended, as the passes bind it. */
export type RenderAppliedLighting = {
  /** The direction sunlight travels, in renderer space. */
  sunDirection: [number | null, number | null, number | null];
  /** The sun's colour, times its light scale. */
  sunColor: [number | null, number | null, number | null];
  /** The ambient as combine binds it: doubled, floored, times its light scale. */
  ambient: [number | null, number | null, number | null];
  /** The hemisphere as combine binds it. */
  hemisphere: [number | null, number | null, number | null];
  /** Distance fog, or none. */
  fog: RenderAppliedFog | null;
  /** `rain_density`, zero for a dry sky. */
  rainDensity: number | null;
  /** `trees_amplitude`, zero for trees standing still. */
  treeSway: number | null;
  /** `water_intensity`. */
  waterIntensity: number | null;
};

/** The screen-space reflections as traced. */
export type RenderAppliedReflections = {
  /** What scales how much of a surface's reflection a traced one replaces, and how much a puddle's coat reflects. */
  intensity: number | null;
  /** The size the rays are traced at, and the pyramid's cells a ray crosses at most. */
  traceSize: RenderTraceSize;
  steps: number;
};

/** What a viewport's frames are drawn with, as the renderer resolved what it was asked: sent as it changes. */
export type RenderAppliedReport = {
  /** What smooths the finished frame: none where a target other than the frame is shown. */
  antialiasing: RenderAntialiasing;
  /** Whether DLSS reconstructs rays as it upscales the frame. */
  isRayReconstructed: boolean;
  /** How much smaller the scene is drawn than the viewport, native for anything but a level. */
  renderScale: RenderScale;
  /** The sun's shadow, or none where no cascade is drawn. */
  shadows: RenderAppliedShadows | null;
  /** The screen's ambient occlusion, or none where it is off or the scene is unlit. */
  ambientOcclusion: RenderAmbientOcclusionSettings | null;
  /**
   * How the ambient occlusion is found, or none where it is not: RTAO asked for is VBAO's search on a GPU that traces
   * no rays.
   */
  ambientOcclusionMethod: RenderAmbientOcclusionMethod | null;
  /** The screen-space indirect light, or none where it is not gathered. */
  indirectLight: RenderAppliedIndirectLight | null;
  /** The screen-space reflections, or none where they are not traced. */
  reflections: RenderAppliedReflections | null;
  /** The height fog, or none where the engine's fog alone is drawn or none at all. */
  heightFog: RenderAppliedHeightFog | null;
  /** Whether the sky is debanded. */
  isSkyDebanded: boolean;
  /** Which bloom is drawn, or none where the frame blooms nothing. */
  bloom: RenderBloomMode | null;
  /** The local lights, or none where they are off. */
  lights: RenderLightsSettings | null;
  /** The grass planted, or none where none is. */
  grass: RenderAppliedGrass | null;
  /** Whether the level's water is drawn. */
  isWater: boolean;
  /** What the weather lights the scene with now, or none for an asset viewer's rig. */
  lighting: RenderAppliedLighting | null;
  /**
   * The lens flare whose sprite the sky draws, its `suns.ltx` section: the sun or the moon; none where the sky shows
   * neither.
   */
  sun: string | null;
};

/** The sun's shadow as drawn. */
export type RenderAppliedShadows = {
  /** Each cascade's width in metres, nearest first, as many as are drawn. */
  cascades: Array<number | null>;
  /** Texels each cascade's map is across, held to what the device allows. */
  resolution: number;
  /** Texels the filter reaches each way. */
  filter: number;
};

/**
 * How an asset viewer lights what it shows, in place of a level's weather: one light from a direction and a uniform
 * ambient, each a colour scaled by an intensity.
 */
export type RenderAssetLighting = {
  /** Degrees above the horizon the light sits at, ninety directly overhead. */
  sunElevation: number | null;
  /** Degrees around the vertical, zero looking along renderer `+z`. */
  sunAzimuth: number | null;
  sunIntensity: number | null;
  /** The light's colour, each channel zero to one. */
  sunColor: [number | null, number | null, number | null];
  ambientIntensity: number | null;
  ambientColor: [number | null, number | null, number | null];
};

/**
 * How an asset viewer stages what it shows: its own light, the backdrop behind it, and how its surfaces are textured
 * where it checks their coordinates or they name no texture.
 */
export type RenderAssetPreview = {
  /** An asset viewer's light, in place of the weather's; none for a level. */
  lighting: RenderAssetLighting | null;
  /**
   * What shows where nothing was drawn and neither the sky nor the fog is, each channel zero to one; none for the
   * level viewer's own.
   */
  backdrop: [number | null, number | null, number | null] | null;
  /**
   * The backdrop laid out as a checkerboard with a second colour, as behind a picture with alpha; none for a plain
   * one.
   */
  backdropCheckerboard: RenderBackdropCheckerboard | null;
  /** Times a uv checker repeats over a surface's base coordinate, drawn in place of its textures; zero for none. */
  checker: number | null;
  /** The colour a surface naming no base texture is drawn, each channel zero to one; none for white. */
  plainColor: [number | null, number | null, number | null] | null;
  /**
   * The scene's one object shown live as its capture draws it, its whole sphere in view: the capture's viewer, lights
   * and look in place of the viewport's camera and every other option but the backdrop; none for the viewport's own.
   */
  object: RenderObjectCapture | null;
};

/**
 * A checkerboard where nothing was drawn, as the one behind a picture with alpha: the backdrop and a second colour in
 * squares.
 */
export type RenderBackdropCheckerboard = {
  /** The second colour, each channel zero to one. */
  color: [number | null, number | null, number | null];
  /** Side of one square, in device pixels of the viewport. */
  size: number | null;
};

/**
 * The graphics API the renderer draws with: every one any platform builds, so settings and reports read alike
 * everywhere; `ALL` is what this platform builds, and the default is its first.
 */
export enum ERenderBackend {
  D3D12 = "d3d12",
  VULKAN = "vulkan",
  /** Apple's API: experimental, as no CI job builds or tests it. */
  METAL = "metal",
}

/** Every `ERenderBackend` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderBackend = `${ERenderBackend}`;

/** Whether the renderer can draw with a backend on this machine: the GPUs it can use, or why it cannot draw. */
export type RenderBackendAvailability = {
  backend: RenderBackend;
  /**
   * Every hardware GPU of the backend with the features the renderer needs, the one chosen automatically first; empty
   * if it cannot draw.
   */
  gpus: Array<RenderGpuDescription>;
  /** Why it cannot draw; none if it can. */
  reason: string | null;
  /** Whether `XRF_RENDER_BACKEND` names it, so the renderer starts on it instead of the settings' choice. */
  isForced: boolean;
};

/** Which bloom glows over the frame's bright parts: the engine's, as the look sets it, or the mip chain. */
export enum ERenderBloomMode {
  /** The engine's own (`phase_bloom`), drawn as the look's bloom settings say. */
  SEPARABLE = "separable",
  /**
   * The mip-chain bloom in its place: the finished frame's bright parts and self-lit surfaces blurred over six halving
   * sizes and back, tonemapped and screened over the frame.
   */
  MIP_CHAIN = "mipChain",
}

/** Every `ERenderBloomMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderBloomMode = `${ERenderBloomMode}`;

/**
 * The engine's bloom (`phase_bloom`): the bright part of the frame blurred over it, as the console sets it, each value
 * held to the range `xrRender_console.cpp` registers for its command.
 */
export type RenderBloomSettings = {
  isEnabled: boolean;
  /** `r2_ls_bloom_threshold`: what the summed brightness loses before it scales the blur. */
  threshold: number | null;
  /** `r2_ls_bloom_kernel_g`: the blur's radius, in texels of its 256-square target. */
  radius: number | null;
  /**
   * `r2_ls_bloom_kernel_scale`: how strong the blur is, from the extended engine's least (the vanilla engine's is
   * 0.5).
   */
  strength: number | null;
};

/**
 * The physical camera the frame is shown through after its resolve: a shutter that blurs what moves, a lens that
 * blurs what stands out of focus, dims its corners and splits colour towards them, and film grain. Every effect is
 * off until turned on; the rest shape each one.
 */
export type RenderCameraSettings = {
  /** Whether what moves across the frame blurs along its motion while the shutter is open. */
  isMotionBlurred: boolean;
  /** The share of a frame the shutter stays open: a half is film's 180° shutter. */
  shutter: number | null;
  /** The longest blur, as a share of the frame's height, so a fast turn smears no further. */
  motionLimit: number | null;
  /** Whether what stands nearer or farther than the focus blurs by the lens's depth of field. */
  isDefocused: boolean;
  /** The lens's aperture as an f-number: lower opens it wider and keeps less in focus. */
  fStop: number | null;
  /** Metres from the camera the lens is focused at, which a pick in the viewer sets. */
  focusDistance: number | null;
  /**
   * The sensor's height in millimetres, which with the view's field of view gives the lens's focal length: 24 is
   * full-frame film's.
   */
  sensorHeight: number | null;
  /** Whether the lens dims the frame's corners, as light reaching the film at an angle falls off. */
  isVignetted: boolean;
  /** How much of the lens's falloff the corners show, from none to all of it. */
  vignetteStrength: number | null;
  /** Whether the frame is shown with film grain, varying every frame. */
  isGrained: boolean;
  /** How strongly the grain shows, by the frame's brightness. */
  grainStrength: number | null;
  /** How many pixels across a grain is. */
  grainSize: number | null;
  /** Whether the lens splits colour towards the frame's edges, its glass bending red and blue apart. */
  isAberrated: boolean;
  /** How far apart the colours split at the corners. */
  aberrationStrength: number | null;
};

/** An opaque colour as CSS states it, eight bits a channel in sRGB. */
export type RenderColor = {
  r: number;
  g: number;
  b: number;
};

/** What a view's light is computed in. */
export enum ERenderColorSpace {
  /**
   * The engine's own: textures, the weather's colours and the lamps lit together as the display-encoded values they
   * are stored as, as every X-Ray renderer lights them.
   */
  GAMMA = "gamma",
  /**
   * Linear light: colours authored as display values decoded before they are lit (textures and the irradiance cubes by
   * the sRGB display's 2.2 power, the weather's and the lamps' colours by their hue alone, keeping the strength the
   * game balanced them at), the scene held as linear light, and the frame shown through a display transform.
   */
  LINEAR = "linear",
}

/** Every `ERenderColorSpace` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderColorSpace = `${ERenderColorSpace}`;

/** Whether the sun's light is shadowed by what the frame's depth shows standing between a surface and the sun. */
export enum ERenderContactShadowMode {
  /** The engine's own: the sun's cascades alone. */
  CASCADES_ONLY = "cascadesOnly",
  /** Contact shadows: each pixel's ray towards the sun marched over the frame's depth, under the cascades. */
  SCREEN_SPACE = "screenSpace",
}

/** Every `ERenderContactShadowMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderContactShadowMode = `${ERenderContactShadowMode}`;

/**
 * Contact shadows: the small shadows the sun's cascades and the lights' maps are too coarse to cast, or the lights
 * without a map do not cast at all, found in the frame's depth.
 */
export type RenderContactShadowSettings = {
  mode: RenderContactShadowMode;
  /** Metres each pixel's ray reaches towards the sun, or towards a light as far as the light at most. */
  length: number | null;
  /** How much of the light what the ray meets takes away: one all of it. */
  intensity: number | null;
  /** Metres behind what the depth shows that it is taken to be solid, near the camera; it grows with distance. */
  thickness: number | null;
  /** Depth reads along each ray. */
  steps: number;
  /**
   * Whether the sun's are marched at the frame's size rather than half of it: at half, a temporal resolve's jitter
   * moves a thin blade on and off the one texel each two by two is marched from, which flickers. A frame upscaled
   * from half its size or less is marched at its full size either way.
   */
  isFullResolution: boolean;
  /** Local lights each pixel marches towards at most, the strongest there: none for the sun's alone. */
  lights: number;
};

/** Whether the sky's gradients are smoothed where its colours fall into visible bands. */
export enum ERenderDebandingMode {
  /** The engine's own: the sky as drawn. */
  OFF = "off",
  /** Smooths banding in the sky's cubes and clouds by averaging each texel with neighbours less than a step apart. */
  SMOOTHED = "smoothed",
}

/** Every `ERenderDebandingMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDebandingMode = `${ERenderDebandingMode}`;

/** Sky debanding settings. */
export type RenderDebandingSettings = {
  mode: RenderDebandingMode;
};

/** Which picture a viewport shows: its finished frame, or one of the targets the frame was built from. */
export enum ERenderDebugView {
  /** The finished frame. */
  FINAL = "final",
  /** The G-buffer's albedo, raw. */
  ALBEDO = "albedo",
  /** The gloss the albedo target carries in its alpha. */
  GLOSS = "gloss",
  /** The view space normal, remapped to colour. */
  NORMAL = "normal",
  /** The baked hemisphere occlusion. */
  HEMI = "hemi",
  /** The baked sun occlusion. */
  SUN = "sun",
  /** The lighting model slice the G-buffer keeps (`material_slice`). */
  MATERIAL = "material",
  /** View distance, logarithmic: near dark, far light. */
  DEPTH = "depth",
  /** What the sun and the lights accumulated. */
  LIGHT = "light",
  /** The screen's occlusion, white where it is off. */
  AMBIENT_OCCLUSION = "ambientOcclusion",
  /** How far each surface moved on the screen since the last frame: red across, green down, grey still. */
  MOTION_VECTORS = "motionVectors",
  /** The indirect light as it would light a white surface, black where it is not gathered. */
  INDIRECT_LIGHT = "indirectLight",
  /**
   * The screen-space reflections as traced: what a ray met in its colour, deep blue where it met nothing and the cube
   * stands, black where nothing is traced.
   */
  REFLECTIONS = "reflections",
  /** How each reflection ray ended, one colour a reason (`common/reflection_end.wgsl`); black where nothing is traced. */
  REFLECTION_ENDS = "reflectionEnds",
  /**
   * How far parallax moved each surface's texture: across in red and down in green about a half, out to the march's
   * reach, over full blue; a half in both where a surface takes parallax but stands past its reach; every other
   * surface a dim grey of its own brightness.
   */
  PARALLAX = "parallax",
  /**
   * Which surfaces are normal mapped: a normal-mapped one's normal in its own tangent space as a normal map colours
   * it, lavender where flat, a terrain's by its four details' normal maps; a surface without one red by its
   * brightness.
   */
  NORMAL_MAPS = "normalMaps",
  /**
   * The height maps parallax reads: a terrain's details' weighed by its mask, an installation's own or derived from
   * their normal maps, and a steep surface's, grey from black low to white high; every other surface a dim blue.
   */
  HEIGHT_MAPS = "heightMaps",
  /**
   * The scene's luminance in stops about middle grey, one colour a stop: blues below, grey at middle grey, green to
   * red above, white six stops over and black six under.
   */
  LUMINANCE = "luminance",
  /** The albedo's luminance read as linear light: grey within the plausible 0.03 to 0.9, blue below, red above. */
  ALBEDO_RANGE = "albedoRange",
  /**
   * How many of the static scene's surfaces were drawn over each pixel, hidden or not: black none, then blue through
   * green and yellow to red at eight.
   */
  OVERDRAW = "overdraw",
  /**
   * How many times the G-buffer shades each 2 by 2 quad of pixels the static scene or the grass shows, once a triangle
   * seen in it: blue once, green twice, yellow three times, red four, black where neither is drawn. A quad of four
   * lanes shades a triangle's pixels and its helpers beside them, so the more triangles a quad sees, the more lanes
   * shade nothing kept. Black where the device cannot name a pixel's triangle.
   */
  QUAD_OVERDRAW = "quadOverdraw",
  /**
   * Which of the sun's cascades shades each pixel, a tint a cascade from the nearest, darker where it shadows, grey
   * past them all; striped within the reach the grass's cards cast their shadows to.
   */
  CASCADES = "cascades",
  /**
   * How many lights the cluster each pixel falls in lists: black none, then blue through green and yellow to red at
   * sixteen.
   */
  LIGHTS_PER_CLUSTER = "lightsPerCluster",
  /**
   * The mip a surface's base texture is read at: green its own size, blue where it is magnified, yellow to red as
   * smaller mips are read; grey where a surface has no base texture.
   */
  SAMPLED_MIP = "sampledMip",
  /** The specular the sun and the lights accumulated, kept apart from their diffuse in the light target's alpha. */
  SPECULAR = "specular",
  /**
   * The detail slots' stored sun (`c_dir`) over their ground and tufts, sixteen greys from black to white with slot
   * edges darkened; dim albedo grey over empty slots, above their heights or elsewhere.
   */
  DETAIL_SUN = "detailSun",
  /** The detail slots' stored hemisphere (`c_hemi`), shown as `DetailSun`. */
  DETAIL_HEMI = "detailHemi",
  /** The detail slots' stored lamp light (`c_r`, `c_g`, `c_b`) as one colour, shown as `DetailSun`. */
  DETAIL_LIGHT = "detailLight",
  /**
   * Each AI map node's standing cover over its cell: the mean of its four directions in sixteen greys, black covered
   * to white open, cell edges darkened; dim albedo grey off the map or above a node.
   */
  AI_HIGH_COVER = "aiHighCover",
  /** Each AI map node's crouching cover, shown as `AiHighCover`. */
  AI_LOW_COVER = "aiLowCover",
  /**
   * How many neighbours each AI map node lacks, shown as `AiHighCover`: green for none, then yellow, orange, red and
   * dark red for one to four.
   */
  AI_LINKS = "aiLinks",
  /**
   * The kind of surface the G-buffer's flags tell at each pixel, the first that holds: grass light green, leaves and
   * the impostors standing for trees deep green, both dimmer where not lit as foliage, self-lit yellow, terrain brown,
   * a steep surface parallax marched blue; every other surface a dim grey of its albedo, black where nothing is drawn.
   */
  G_BUFFER_FLAGS = "gBufferFlags",
  /**
   * FSR's masks at each pixel's drawn texel: how reactive it is (moving apart from what it lands on, or a plant the
   * wind moved) in red, how disoccluded in green, how far its shading changed in blue.
   */
  FSR_MASKS = "fsrMasks",
  /** How far FSR trusts each pixel's history, from black for none to white; red where it starts afresh. */
  FSR_HISTORY_TRUST = "fsrHistoryTrust",
  /**
   * FSR's thin-feature locks: each pixel's lock in green, full where it holds the history against clamping; red
   * where a new lock was found this frame.
   */
  FSR_LOCKS = "fsrLocks",
  /** How strongly FSR finds each pixel's luma flickering back to an earlier frame's, which lets its history hold. */
  FSR_LUMA_INSTABILITY = "fsrLumaInstability",
  /**
   * How much of each pixel FSR takes from this frame rather than its history, from black for none to white for all,
   * as its square root so a frame's usual small share reads.
   */
  FSR_FRAME_SHARE = "fsrFrameShare",
}

/** Every `ERenderDebugView` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDebugView = `${ERenderDebugView}`;

/**
 * The GPU the renderer draws every viewport on, and what it can do: the same for each viewport, changing only as DLSS
 * finishes starting or as the renderer starts again on another GPU or graphics API.
 */
export type RenderDeviceReport = {
  /** The graphics API drawn with. */
  backend: RenderBackend;
  /** The GPU drawn on. */
  adapter: string;
  /**
   * Whether it traces rays, by hardware ray query: what the reflections' and the water's tracing of what the screen
   * misses needs.
   */
  hasRayQueries: boolean;
  /** Whether it upscales with DLSS, and what it lacks where it does not. */
  dlss: RenderDlssAvailability;
  /** Whether it reconstructs rays with DLSS, and what it lacks where it does not. */
  rayReconstruction: RenderDlssAvailability;
};

/**
 * What turns linear lighting's scene-referred frame into the display's colours, before it is encoded for the
 * display. Gamma lighting always shows its frame by the engine's curve.
 */
export enum ERenderDisplayTransform {
  /**
   * The engine's curve, `x (1 + x / W²) / (1 + x)` a channel, white at 1.7, over the light encoded for the display as
   * the engine's values are: the authored levels shown as the engine shows them. Each channel clips on its own, so
   * bright colours walk to yellow and white.
   */
  ENGINE = "engine",
  /**
   * AgX (Troy Sobotka; Blender's default view since 4.0): a log encoding and a sigmoid over a rotated, inset gamut,
   * so highlights roll off towards white without their hues walking.
   */
  AGX = "agx",
  /**
   * Khronos PBR Neutral (2024): colours kept as they are up to a shoulder near white, then compressed and desaturated,
   * for materials read as authored; its toe, which squares the dark, is left out.
   */
  PBR_NEUTRAL = "pbrNeutral",
}

/** Every `ERenderDisplayTransform` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDisplayTransform = `${ERenderDisplayTransform}`;

/** Whether a viewport's GPU upscales with DLSS, or reconstructs rays with it, and where it does not, what it lacks. */
export enum ERenderDlssAvailability {
  AVAILABLE = "available",
  /** The build has no DLSS: it was built without the `dlss` feature. */
  UNBUILT = "unbuilt",
  /** The GPU or its driver has no DLSS, or none of the feature. */
  UNSUPPORTED = "unsupported",
}

/** Every `ERenderDlssAvailability` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDlssAvailability = `${ERenderDlssAvailability}`;

/** Which of DLSS's models upscales: NVIDIA's pick for each quality, or one for every quality. */
export enum ERenderDlssPreset {
  /**
   * NVIDIA's pick, which a driver update may change: K for DLAA, Quality and Balanced, M for Performance, L for Ultra
   * Performance.
   */
  DEFAULT = "default",
  /** Transformer, like K, with slightly less ghosting and more flicker. */
  J = "j",
  /** Transformer: the best image, at the highest cost. */
  K = "k",
  /** NVIDIA's model for Ultra Performance. */
  L = "l",
  /** NVIDIA's model for Performance. */
  M = "m",
}

/** Every `ERenderDlssPreset` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDlssPreset = `${ERenderDlssPreset}`;

/** A drawable kind beside the static scene, as a report names it. */
export enum ERenderDrawableKind {
  /** The grass's tufts. */
  GRASS = "grass",
}

/** Every `ERenderDrawableKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDrawableKind = `${ERenderDrawableKind}`;

/**
 * What a drawable kind beside the static scene came to in a view on a recent frame: what its cull kept and the most
 * its lists hold.
 */
export type RenderDrawableReport = {
  kind: RenderDrawableKind;
  /** What the cull kept, read back a frame or more late; past `capacity` the rest went undrawn. */
  drawn: number;
  /** What the lists hold at most, none while the kind draws nothing. */
  capacity: number;
};

/**
 * The engine's exposure (`r2_tonemap`): the frame's average luminance measured every frame, and the scale the tonemap
 * multiplies by moved towards `middle_gray / luminance` at the adaptation's rate.
 */
export type RenderExposureSettings = {
  /** Off, the tonemap multiplies by one, the engine's answer at noon. */
  isEnabled: boolean;
  /** `r2_tonemap_amount`: how far from no adaptation towards the whole of it. */
  amount: number | null;
  /** `r2_tonemap_middlegray`: the luminance the frame is brought towards. */
  middleGray: number | null;
  /** `r2_tonemap_lowlum`: what the luminance is floored at, so a black frame is not brightened without end. */
  lowLuminance: number | null;
  /** `r2_tonemap_adaptation`: how fast the scale follows the frame. */
  adaptation: number | null;
  /**
   * Stops linear lighting's exposure lifts the frame over the level it meters it at, or lowers it where negative;
   * the engine's exposure has no such setting.
   */
  compensation: number | null;
};

/**
 * What colour the fog takes at the anchored light levels: the weather's own, the sky's as drawn along each view (as
 * HDRP's fog in Sky Color mode and Godot's aerial perspective take theirs under an authored sky), or half of each.
 * The authored levels and the engine's light keep the weather's.
 */
export enum ERenderFogColour {
  /** The weather's fog colour, as the game draws it. */
  WEATHER = "weather",
  /**
   * Half the weather's colour and half the sky's along the view: the weather's tint kept, the distance taking the
   * sky's direction.
   */
  BLEND = "blend",
  /** The sky's colour along the view: the land fades into the sky with no seam, the weather's fog colour left out. */
  SKY = "sky",
}

/** Every `ERenderFogColour` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderFogColour = `${ERenderFogColour}`;

/**
 * What fog closes the level in: the weather's distance fog alone, or that fog thickened low down and scattering the
 * frame's light.
 */
export enum ERenderFogMode {
  /** The engine's own: the weather's distance fog. */
  DISTANCE = "distance",
  /**
   * The distance fog thickened below a height and tinted towards the sun there, with the bright parts of the frame
   * blurred into where it lies.
   */
  HEIGHT = "height",
}

/** Every `ERenderFogMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderFogMode = `${ERenderFogMode}`;

/** How the fog is drawn beyond the weather's own keys, and the height fog's strengths. */
export type RenderFogSettings = {
  mode: RenderFogMode;
  /** Metres either side of the world's zero height over which the height fog rises from none, above, to whole, below. */
  height: number | null;
  /** How much thicker the distance fog grows where the height fog is whole: one doubles it. */
  density: number | null;
  /** How far the height fog takes the sun's colour where the view faces the sun. */
  sunColor: number | null;
  /** How readily the bright parts of the frame are blurred into the fog: none blurs nothing. */
  scattering: number | null;
  /**
   * The fog's share past which fogged surfaces fade into the sky behind them, whole where the fog is: none fades them
   * by the fog's square from the first, as the engine does, which shows the sky through the middle distance.
   */
  skyFade: number | null;
  /** What colour the fog takes at the anchored light levels. */
  colour: RenderFogColour;
};

/** How trees and grass move in the wind. */
export enum ERenderFoliageMode {
  /**
   * The engine's own: each tree leant by a wind turning through the weather's `trees_*` keys, each waving tuft by
   * its wave.
   */
  SWAY = "sway",
  /** Trunks swinging downwind and branches and grass carried by a flow field drifting with the weather's wind. */
  FLOW_FIELD = "flowField",
}

/** Every `ERenderFoliageMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderFoliageMode = `${ERenderFoliageMode}`;

/** How trees and grass move in the wind, the flow-field motion's strengths, and what sunlight does at their leaves. */
export type RenderFoliageSettings = {
  mode: RenderFoliageMode;
  /** The least share of the strongest wind the foliage moves at, from nothing to one. */
  minSpeed: number | null;
  /**
   * How fast the grass's flow field drifts, how far it tosses the tufts, how far the wind pushes them downwind, and
   * how much its gusts lift them.
   */
  grassSpeed: number | null;
  grassTurbulence: number | null;
  grassPush: number | null;
  grassWave: number | null;
  /**
   * How far gusts travelling with the wind calm and drive what it moves, and tilt the grass, none at nothing; and how
   * many metres apart they stand.
   */
  gusts: number | null;
  gustSpacing: number | null;
  /** How fast the branches' flow field drifts, how fast the trunks swing, and how far. */
  treesSpeed: number | null;
  treesTrunk: number | null;
  treesBend: number | null;
  /** How much sunlight leaves and grass pass through from behind, and how much of the sun's colour that light keeps. */
  sssIntensity: number | null;
  sssColor: number | null;
  /** The share of the sun the trees' leaves take from what stands behind them, from nothing to all of it. */
  shadowStrength: number | null;
};

/** Where the render thread's time goes a frame, mean milliseconds over a report's span. */
export type RenderFramePhases = {
  /**
   * Moving the cameras and weathers on, feeding the scenes what the world posted, and uploading the textures that
   * arrived.
   */
  update: number | null;
  /** Waiting for the window's next image. */
  acquire: number | null;
  /** Asking for what each view draws with: its overlays, its weather's textures and the heights its parallax reads. */
  load: number | null;
  /** Readying the frame: its uniforms, culling arguments, lights, particles and water. */
  prepare: number | null;
  /** Recording the level's passes and the window's own pass, which every viewport's picture is drawn into. */
  record: number | null;
  /** Readying the window pass's pipelines for each window's image format. */
  compose: number | null;
  /** Encoding what was recorded into the graphics API's commands, which wgpu leaves until the encoder is finished. */
  encode: number | null;
  /** Handing the encoded frame to the queue. */
  submit: number | null;
  /** Presenting it. */
  present: number | null;
};

/** How often a viewport's frames are drawn and how they are presented. */
export type RenderFrameRate = {
  /**
   * Frames a second drawn at most, up to `MOST`, or none (or zero) for no cap: presented at the display's refresh
   * while `is_vsync`, and as fast as a frame is drawn otherwise.
   */
  limit: number | null;
  /**
   * Frames a second drawn at most while the application is in the background, up to `MOST` and never more than
   * `limit`; none, or zero, draws by `limit` there too. Settings stored before it read as none.
   */
  backgroundLimit?: number | null;
  /** Whether a frame waits for a refresh of the display to be presented, which a faster limit stops at. */
  isVsync: boolean;
};

/**
 * What a viewport's recent frames cost, reported a few times a second while it draws. The GPU drawing them is the
 * renderer's `RenderDeviceReport`, the same for every viewport.
 */
export type RenderFrameReport = {
  /** Frames presented a second over the reported span. */
  framesPerSecond: number | null;
  /** Mean milliseconds between presented frames. */
  frameTime: number | null;
  /** Longest milliseconds between two presented frames. */
  frameTimeMax: number | null;
  /** Milliseconds between each two presented frames over the span, in order. */
  frameTimes: Array<number | null>;
  /** Mean milliseconds of the render thread's own work a frame: recording and submitting, not waiting. */
  cpuTime: number | null;
  /** Milliseconds of the render thread's own work each frame over the span, in order. */
  cpuTimes: Array<number | null>;
  /**
   * Mean milliseconds the GPU spent on a frame from its first command to its last, whether or not its passes are
   * timed; none where the device cannot time it.
   */
  gpuTime: number | null;
  /** Milliseconds the GPU spent on each frame read back over the span, in order; each comes back a few frames late. */
  gpuTimes: Array<number | null>;
  /**
   * Mean render latency over the frames read back: milliseconds from a frame's camera read to the GPU finishing its
   * last command, so the render thread's work, the queue and the GPU's, never the present queue or the display's
   * scanout; none where the GPU's clock cannot be placed on the CPU's (D3D12 alone can) or the device cannot time it.
   */
  renderLatency: number | null;
  /** Whether NVIDIA Reflex paced the frames when the span was reported. */
  isReflex: boolean;
  /**
   * NVIDIA's game-to-render latency from the driver's report of its recent frames: mean milliseconds from a frame's
   * simulation start, its sleep done, to the GPU finishing it; none while Reflex does not pace the frames or before
   * the driver has whole ones.
   */
  reflexLatency: number | null;
  /** Where the render thread's time goes a frame, waiting for the window's image and presenting included. */
  phases: RenderFramePhases;
  /** What each encode group cost the render thread a frame, in the order the frame records them. */
  groups: Array<RenderGroupCost>;
  /** Drawn width, in device pixels. */
  width: number;
  /** Drawn height, in device pixels. */
  height: number;
  /** The scene's width as rendered, smaller than the drawn one where it is upscaled. */
  renderWidth: number;
  /** And its height. */
  renderHeight: number;
  /** The width the frame is resolved at before it is rescaled to the drawn one. */
  outputWidth: number;
  /** And its height. */
  outputHeight: number;
  /** What smooths the frame, and upscales it where it resolves temporally. */
  antialiasing: RenderAntialiasing;
  /** Whether DLSS reconstructs rays as it upscales the frame. */
  isRayReconstructed: boolean;
  /** Whether its passes were timed on the GPU over the span. */
  isGpuTimed: boolean;
  /**
   * What each pass cost on the GPU, in frame order; none while untimed. Copies and structure builds are left out where
   * the device stamps passes' own ends alone, as Apple's GPUs do.
   */
  passes: Array<RenderPassCost>;
  /**
   * Pipelines made on first use since the renderer drew its first frame, each stalling the frame that asked for it;
   * those a shader reload makes again are not counted.
   */
  latePipelines: number;
  /** The level's static draws' pools and cull, empty without a level. */
  staticDraws: RenderStaticReport;
  /** The level's local lights, empty without a level. */
  lights: RenderLightsReport;
  /** The level's particle systems, empty without a level. */
  particles: RenderParticlesReport;
  /** Each drawable kind beside the static scene the view holds, the grass among them; none without a level. */
  drawables: Array<RenderDrawableReport>;
  /** Milliseconds the last sector taken in took to put into the scene, on the render thread. */
  sectorTime: number | null;
  /** What the renderer holds on the GPU. */
  memory: RenderMemoryReport;
  /** What the view's spot meter read, a frame or more late; none while it does not meter. */
  meter: RenderMeterReading | null;
  /** What the frame graph made of its latest frame, none before its first. */
  graph: RenderGraphReport | null;
  /** The long job the viewport runs, if any. */
  job: RenderViewportJob | null;
};

/** How glass is drawn. */
export enum ERenderGlassMode {
  /** The engine's own: its base blended over what is behind it, mixed toward the sky's cube where it is thin. */
  BLENDED = "blended",
  /**
   * Physically based glass: what stands behind it refracted, blurred where it is dirty, the sky reflected by the
   * fresnel and the sun's highlight on it.
   */
  REFRACTIVE = "refractive",
}

/** Every `ERenderGlassMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderGlassMode = `${ERenderGlassMode}`;

/** How glass is drawn, and the refractive glass's strengths. */
export type RenderGlassSettings = {
  mode: RenderGlassMode;
  /** How far the refractive glass bends what is behind it, one as designed; none draws it flat. */
  refraction: number | null;
};

/** A GPU a backend can draw on: its identity, its name and its driver. */
export type RenderGpuDescription = {
  gpu: RenderGpu;
  name: string;
  /** The driver and its version as the API reports them, for example `NVIDIA 617.14`; none if it reports neither. */
  driver: string | null;
};

/**
 * How linear lighting's frame is graded before its display transform, in scene-referred light: its contrast about
 * middle grey, a power of its luminance in stops, and its saturation, a mix from its own luminance; one leaves each.
 */
export type RenderGradingSettings = {
  contrast: number | null;
  saturation: number | null;
};

/** One pass a viewport's frame ran, as the frame graph placed it. */
export type RenderGraphPass = {
  name: string;
  kind: RenderGraphPassKind;
  /** The encode group it is recorded in. */
  group: string;
  /** The render pass it draws in, which the raster passes beside it may share. */
  renderPass: number | null;
};

/**
 * What kind of pass a frame graph ran: a raster or compute pass, or an encoder pass recording copies and readbacks; a
 * bridge is an encoder pass the graph cannot check.
 */
export enum ERenderGraphPassKind {
  RASTER = "raster",
  COMPUTE = "compute",
  ENCODER = "encoder",
  BRIDGE = "bridge",
}

/** Every `ERenderGraphPassKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderGraphPassKind = `${ERenderGraphPassKind}`;

/**
 * What the frame graph made of a frame a viewport drew: its passes and its window's, in the order they ran, the
 * passes culled, the encode groups, the render passes, and the transients the whole frame made with the pooled
 * resources they share.
 */
export type RenderGraphReport = {
  passes: Array<RenderGraphPass>;
  culled: Array<string>;
  groups: Array<string>;
  /** Render passes the whole frame began. */
  renderPassCount: number;
  transients: Array<RenderGraphTransient>;
  /** Bytes the transients would take apart, and the pooled textures and buffers they share and their bytes. */
  transientBytes: number;
  pooledCount: number;
  pooledBytes: number;
};

/**
 * Which of the frame graph's mechanisms every frame compiles with, each to be turned off alone, or all for serial
 * mode, to bisect a difference in a capture.
 */
export type RenderGraphSettings = {
  /** Drops passes whose effects nothing reads. */
  isCulling: boolean;
  /** Lets transients whose lifetimes do not overlap share one texture or buffer. */
  isPooling: boolean;
  /** Draws consecutive raster passes into the same attachments in one render pass. */
  isMerging: boolean;
  /** Records each encode group into an encoder of its own, in parallel; off, the whole frame is one. */
  isGrouping: boolean;
};

/**
 * One resource a frame made for itself, as the frame graph placed it: its label, the pooled texture or buffer of its
 * kind it shares, the passes it lives between, and its bytes.
 */
export type RenderGraphTransient = {
  label: string;
  isTexture: boolean;
  ordinal: number;
  first: number;
  last: number;
  bytes: number;
};

/**
 * Grass bent aside by what moves through it, as Screen Space Shaders' interactive grass bends it
 * (`ssfx_grass_interactive`, `ssfx_int_grass_params_1`): the camera, as the player, and the host's benders, each
 * pushing the tufts about it aside and down by their height over the ground. Which benders a host gives is the host's
 * own setting.
 */
export type RenderGrassBendingSettings = {
  isEnabled: boolean;
  /** Whether the camera bends the grass about it, as the player does (`ssfx_grass_interactive.x`). */
  isCameraBending: boolean;
  /**
   * Metres about the camera, and about a bender of no reach of its own, the grass bends to
   * (`ssfx_int_grass_params_1.x`).
   */
  radius: number | null;
  /** How far a bend pushes a tuft aside, and how far down (`ssfx_int_grass_params_1.y`, `.z`). */
  horizontal: number | null;
  vertical: number | null;
};

/**
 * The grass (`CDetailManager`): planted on the GPU around the camera as the engine plants it, and drawn into the
 * G-buffer. The engine's are 49 metres round at a density of 0.6 (`r__detail_radius`, `r__detail_density`).
 */
export type RenderGrassSettings = {
  isEnabled: boolean;
  /**
   * How far apart a slot's candidates stand, from 0.2 (the densest) to 0.99 (the sparsest): `r__detail_density`, a
   * spacing. The console goes to 0.1, six times the game's; past three times it at the widest radius the grass's
   * buffers outgrow what the GPU process holds and the renderer crashes.
   */
  density: number | null;
  /** Whole metres around the camera grass is planted to: `r__detail_radius`. */
  radius: number | null;
  /** What every planted tuft is scaled by: `r__detail_height`. */
  height: number | null;
  /** How the trees and the grass move in the wind. */
  foliage: RenderFoliageSettings;
  /**
   * Degrees of slope past which a tuft is not planted, thinning over the last fifth: ninety for none, as the engine
   * plants on any ground.
   */
  slopeLimit: number | null;
  /** Whether a tuft stands along its ground's normal rather than straight up. */
  isAligned: boolean;
  /** How the camera and what moves through the grass bend it aside. */
  bending: RenderGrassBendingSettings;
  /**
   * Whether the grass casts shadows at all: the contact shadows' within `shadow_radius`, and as cards (`GrassCards`)
   * the sun's and the lamps' traced under ray reconstruction or a traced occlusion, the sun's drawn into its
   * `shadow_cascades` nearest cascades otherwise, as Screen Space Shaders' `ssfx_grass_shadows` draws them. Neither
   * engine shadows its grass.
   */
  isShadowed: boolean;
  /**
   * Metres from the camera the grass casts shadows to, 150 at most, fading over the last fifth of them: the cards' as
   * far as their cascades reach, the contact shadows' past them.
   */
  shadowRadius: number | null;
  /**
   * The share of a light a blade keeps off what lies behind it, by every shadow the grass casts: one shades as a wall
   * does, less lets light through as a tuft's thin blades do.
   */
  shadowStrength: number | null;
  /** How many of the sun's nearest cascades the cards are drawn into: none for the contact shadows alone. */
  shadowCascades: number;
};

/**
 * What one of the frame graph's encode groups cost the render thread a frame, mean milliseconds over a report's span:
 * the groups record and are encoded at once on threads of their own, so the longest bounds the frame's encoding.
 */
export type RenderGroupCost = {
  name: string;
  /** Recording its passes. */
  record: number | null;
  /** wgpu's encoding of what was recorded, in the encoder's `finish`. */
  finish: number | null;
};

/**
 * A picture a helper draws at a point at a constant size on screen: a cell of the renderer's icon atlas
 * (`assets/helpers/icons.png`), each rasterised from the Material icon its row of [`RENDER_HELPER_ICONS`] names, as
 * the page shows the same one beside the kind.
 */
export enum ERenderHelperIcon {
  LIGHT = "light",
  SOUND = "sound",
  PARTICLES = "particles",
  ACTOR_START = "actorStart",
  STALKER = "stalker",
  CREATURE = "creature",
  TRADER = "trader",
  SQUAD = "squad",
  SMART_COVER = "smartCover",
  PATROL_POINT = "patrolPoint",
  GRAPH_POINT = "graphPoint",
  RESPAWN_POINT = "respawnPoint",
  /** A spawn point known only by its section, before any game config is read. */
  SPAWN_POINT = "spawnPoint",
}

/** Every `ERenderHelperIcon` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderHelperIcon = `${ERenderHelperIcon}`;

/**
 * One icon's row of the icon table: the icon, and the Material icon it is drawn from, by its `@mui/icons-material`
 * module name.
 */
export type RenderHelperIconEntry = {
  icon: RenderHelperIcon;
  material: string;
};

/**
 * Which of a level's helpers a view draws and how: the kinds switched on, the objects hidden, selected and hovered, how
 * an occluded wire shows, and whether what no helper covers fades.
 */
export type RenderHelperOptions = {
  /** Whether helpers draw at all. */
  isShown: boolean;
  /** The kinds drawn, a bit a kind as the helpers number them. */
  kinds: number;
  /** The objects drawn nothing of, by the ids the helpers carry, ascending. */
  hidden: Array<number>;
  /** The objects drawn as selected, never faded, by the ids the helpers carry, ascending. */
  selected: Array<number>;
  /** The object under the pointer, drawn lifted and never faded, by the id its helper carries. */
  hovered: number | null;
  /** How strongly a wire behind what is drawn shows, from 0 to 1. */
  occludedStrength: number | null;
  /** What every kind's draw distance is scaled by. */
  distanceScale: number | null;
  /** Whether the frame is dimmed and greyed wherever no marked model or selection covers it ("Fade the rest"). */
  isRestFaded: boolean;
};

/**
 * The extended engine's `img_corrections`, which `combine_2` applies to the finished frame: `r__exposure`, `r__gamma`,
 * `r__saturation` and `r__color_grading`, each held to the range `xrRender_console.cpp` registers, so gamma is never
 * zero.
 */
export type RenderImageCorrections = {
  /** What the frame is multiplied by. */
  exposure: number | null;
  /** The power the frame is raised to, inverted. */
  gamma: number | null;
  /** How far from grey towards the frame's own colour: one leaves it. */
  saturation: number | null;
  /** The colour the mid tones are graded towards; black grades nothing. */
  grading: [number | null, number | null, number | null];
};

/** Whether the light surfaces bounce onto each other is gathered from what the frame shows. */
export enum ERenderIndirectLightMode {
  /** The engine's own: the hemisphere and the ambient alone stand for every bounce. */
  AMBIENT = "ambient",
  /** Screen-space indirect light: the sunlight and lamplight on what the frame shows, bounced once onto what faces it. */
  SCREEN_SPACE = "screenSpace",
}

/** Every `ERenderIndirectLightMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderIndirectLightMode = `${ERenderIndirectLightMode}`;

/**
 * Screen-space indirect light: what the sun and the lamps light on screen, bounced once onto the surfaces facing it,
 * searched as VBAO searches and with it where VBAO occludes.
 */
export type RenderIndirectLightSettings = {
  mode: RenderIndirectLightMode;
  /** How much of the bounced light is added: one all of it. */
  intensity: number | null;
  /** Metres around a point it is gathered from; the occlusion's radius where that is further. */
  radius: number | null;
  /** Steps the search takes past the occlusion's radius out to the light's. */
  steps: number;
};

/** Every `kind` the `RenderLevelHit` union is told apart by, so a switch or a comparison names one. */
export enum ERenderLevelHit {
  /** A surface the level compiled. */
  SURFACE = "surface",
  /** An object the level's spawn places. */
  SPAWN = "spawn",
  /** A level object's helper, met within a few pixels of its wire, wherever it stands. */
  HELPER = "helper",
}

/**
 * What of a level is drawn under a point of a viewport, where the ray from the eye met it, in renderer space, and how
 * far ahead of the camera along its view: metres a lens focuses by.
 */
export type RenderLevelHit =
  /** A surface the level compiled. */
  | {
      kind: "surface";
      sector: number;
      /** The shader table entry drawing it. */
      shaderId: number;
      /** The sector's instanced mesh it is one place of, or none for its baked geometry. */
      mesh: number | null;
      /** Which place of the mesh it is, or none for the baked geometry. */
      place: number | null;
      /** Whether it is a clump of trees drawn as its impostor. */
      isImpostor: boolean;
      point: [number | null, number | null, number | null];
      depth: number | null;
    }
  /** An object the level's spawn places. */
  | {
      kind: "spawn";
      /** Its index among the level's spawned objects. */
      object: number;
      point: [number | null, number | null, number | null];
      depth: number | null;
    }
  /** A level object's helper, met within a few pixels of its wire, wherever it stands. */
  | {
      kind: "helper";
      /** The id its helper carries. */
      object: number;
      point: [number | null, number | null, number | null];
      depth: number | null;
    };

/** Graphics libraries shipped beside the application; currently only the DLSS runtime. */
export type RenderLibraries = {
  /**
   * The DLSS runtime's file version, for example `310.9.1.0`; none if the build has no DLSS or the library is missing
   * from the bundle.
   */
  dlss: string | null;
};

/**
 * How the lamps fall off at the anchored light level: by the windowed inverse square, as light falls off in the world,
 * or by the engine's own curve, as Unreal keeps an exponent falloff for lights not authored physically. The authored
 * levels keep the engine's, which their summed decode makes a pool of; the physical levels the inverse square.
 */
export enum ERenderLightFalloff {
  /**
   * The windowed inverse square from the lamp's bulb, at the intensity that gives as much light within its reach as
   * the engine's falloff: a pool about the bulb, dimmer towards the reach.
   */
  PHYSICAL = "physical",
  /** The engine's `1 - d²/r²`: the game's flat lamp-lit rooms. */
  ENGINE = "engine",
}

/** Every `ERenderLightFalloff` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightFalloff = `${ERenderLightFalloff}`;

/**
 * How bright linear lighting's sources stand against each other and the day: as the weathers and the lamps are
 * authored, or brought to the real world's.
 */
export enum ERenderLightLevel {
  /**
   * The weathers' and the lamps' own levels in linear lighting's units: a night as bright as the game authors it,
   * a lamp a thousand times a real one.
   */
  AUTHORED = "authored",
  /**
   * The authored levels as additive linear light: each light anchored, per channel, so open shade shows the engine's
   * decoded hemisphere and ambient, full sun the engine's decoded sum, and a lamp its decoded colour over the ambient,
   * the lights adding linearly between, where the authored levels decode their sum once as the engine's display does.
   */
  ANCHORED = "anchored",
  /**
   * The real world's: the weather's light dimmed with its sky towards a moonlit night of a fraction of a lux, the lamps
   * and the self-lit surfaces brought to real lamps', and the exposure held from showing the dark more than a few stops
   * under middle grey.
   */
  PHYSICAL = "physical",
}

/** Every `ERenderLightLevel` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightLevel = `${ERenderLightLevel}`;

/**
 * How a game's console scales the weather's light (`r2_sun_lumscale`, `r2_sun_lumscale_hemi`,
 * `r2_sun_lumscale_amb`): the sun's colour, and the hemisphere and the ambient the deferred frame is combined with,
 * each held to the range `xrRender_console.cpp` registers.
 */
export type RenderLightScales = {
  sun: number | null;
  hemi: number | null;
  ambient: number | null;
};

/** How a shadowed local light's map is compared. */
export enum ERenderLightShadowFilter {
  /** `shadow_hw`: four bilinear comparisons 0.6 of a texel off the point, at `r2_ls_depth_bias` -0.0003, as vanilla. */
  ENGINE = "engine",
  /** The extended engine's `shadow_pcss`: a blocker search, then a penumbra of twelve comparisons, at its -0.001 bias. */
  SOFT = "soft",
}

/** Every `ERenderLightShadowFilter` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightShadowFilter = `${ERenderLightShadowFilter}`;

/**
 * Which shadowed lamps draw shafts: those the view's engine gives them, as the game does, or every one, as the
 * extended engine forces them on, so a level whose data asks for none can be seen with them.
 */
export enum ERenderLightShafts {
  /**
   * The engine's choice: under vanilla the lamps whose spawn or zone asks, under the extended engine every described
   * one.
   */
  ENGINE = "engine",
  /** Every shadowed lamp: one that asks at its own shaft values, any other at the engine's defaults. */
  SHADOWED = "shadowed",
}

/** Every `ERenderLightShafts` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightShafts = `${ERenderLightShafts}`;

/** What a level's local lights came to on the last frame counted. */
export type RenderLightsReport = {
  /** Lights standing in view and lit. */
  inView: number;
  /** Of them, lights lit with their shadows. */
  shadowed: number;
  /** Of those, lights drawing their shafts. */
  volumetric: number;
  /** Lights in view past the most a frame holds, the farthest. */
  excess: number;
  /** Texels of the shadow atlas held, of its whole. */
  atlas: RenderPoolUse;
  /** Clusters of the view more lights reached than one holds, and the lights they left out. */
  fullClusters: number;
  dropped: number;
};

/** The level's local lights: binned into clusters of the view, and accumulated after the sun in one pass. */
export type RenderLightsSettings = {
  isEnabled: boolean;
  /** Whether the level file's own lights are drawn too, which the engine does only with `r2_allow_r1_lights`. */
  isLevelLights: boolean;
  /** Whether a light the engine shadows casts its shadows. */
  isShadowed: boolean;
  shadowFilter: RenderLightShadowFilter;
  /** Whether shadowed lights draw their shafts (`r2_volumetric_lights`), as the view's engine gives them out. */
  isVolumetric: boolean;
  /** Which shadowed lights draw shafts. */
  shafts: RenderLightShafts;
  /** What every lamp's shafts are scaled by, the engine's slices and the froxel volumetric light's scattering alike. */
  shaftStrength: number | null;
  /** How the lamps fall off at the anchored light level (`RenderViewOptions::is_falloff_inverse_square`). */
  falloff: RenderLightFalloff;
};

/**
 * How long a viewport's level had been opening when each part of it finished, each noted the first frame it is seen
 * finished; none for a part not finished yet.
 */
export type RenderLoadDurations = {
  /** Every sector taken in or failed. */
  sectors: number | null;
  /** Every spawned object's model in the scene. */
  spawn: number | null;
  /** The grass read. */
  grass: number | null;
  /** The local lights read. */
  lights: number | null;
  /** The particle systems read. */
  particles: number | null;
  /** Everything resident, every texture settled last: the whole load. */
  ready: number | null;
};

/**
 * Something of a level that could not be read, by what names it, and why: a sector by its index, a spawned model by
 * its visual's name.
 */
export type RenderLoadFailure = {
  name: string;
  reason: string;
};

/**
 * How far a viewport's level has been read and put on the GPU, sent as `RenderViewportEvent::Load` for the level drawn
 * and answered to a caller polling `describe_load` for the level last asked for.
 */
export type RenderLoadReport = {
  /** The scene it reports on, as showing the level named it. */
  scene: number;
  /** Sectors resident on the GPU. */
  sectors: number;
  /** Sectors the level has. */
  sectorsTotal: number;
  /** Bytes of the sectors resident, packed. */
  bytes: number;
  /** Models of the level's objects read or given up on. */
  models: number;
  /** Models the level's objects stand as, none before its spawn is read. */
  modelsTotal: number;
  /** Textures uploaded or given up on. */
  textures: number;
  /** Textures the level samples: its scene's, its lights' projectors and its particles'. It grows as they are read. */
  texturesTotal: number;
  /** Bytes on the GPU of the textures it samples that are uploaded, one sampled by several levels counted in each. */
  textureBytes: number;
  /**
   * Whether everything is resident, so the level draws as it will: every sector taken in, the spawn, grass, lights and
   * particles read, every skeleton asked for read, every acceleration structure built, and every texture settled.
   */
  isReady: boolean;
  /** How long each part took to finish, timed from when the level began opening. */
  durations: RenderLoadDurations;
};

/**
 * What decides how much of a level's static geometry draws at a distance: the engine's screen area thresholds, each in
 * pixels of a 90 degree lens before `r__geometry_lod` scales them.
 */
export type RenderLodSettings = {
  /** Whether distant trees are drawn as their impostors. */
  isImpostors: boolean;
  /** `r__geometry_lod`: every screen area threshold scales with it. */
  geometryLod: number | null;
  /** `r_ssaLOD_A` and `r_ssaLOD_B`: a clump's impostor draws below the first, its trees above the second. */
  ssaA: number | null;
  ssaB: number | null;
  /** `r_ssaDISCARD`: an instanced place smaller on screen than this is not drawn. */
  ssaDiscard: number | null;
  /** `r_ssaGLOD_start` and `r_ssaGLOD_end`: a progressive mesh is whole above the first, coarsest below the second. */
  ssaGlodStart: number | null;
  ssaGlodEnd: number | null;
};

/**
 * NVIDIA Reflex Low Latency for a low-latency window's frames (`RenderWindowHost::is_low_latency`), as NVIDIA's own
 * settings name its modes. Where Reflex is unavailable (another GPU, Vulkan) or no window is low latency, the frames
 * are paced as with it off.
 */
export enum ERenderLowLatency {
  /** The renderer paces the frames itself. */
  OFF = "off",
  /** The driver starts each frame just in time for the GPU, so none waits queued for it. */
  ON = "on",
  /**
   * On, with the GPU held at its highest clocks whatever its load: lower latency where the CPU bounds the frame, at
   * the cost of power.
   */
  BOOST = "boost",
}

/** Every `ERenderLowLatency` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLowLatency = `${ERenderLowLatency}`;

/** A level map asked of a viewport: an area in engine space seen straight down, `width` by `height` pixels. */
export type RenderMapCapture = {
  /** The area's least `x` and `z`, the map's left and bottom edges. */
  minX: number | null;
  minZ: number | null;
  /** Its greatest `x` and `z`, the map's right and top edges. */
  maxX: number | null;
  maxZ: number | null;
  /** The heights between which the level is drawn: what stands below `bottom` or above `top` is cut away. */
  bottom: number | null;
  top: number | null;
  /** The map's pixels across and down. */
  width: number;
  height: number;
  /** Times over on each side a tile is drawn before it is reduced to the map's pixels. */
  supersampling: number;
  /** Frames each tile is drawn from where it stands before the one kept, for what builds over frames to settle. */
  settleFrames: number;
  /** Whether the grass is planted over each tile, which `CDemoRecord`'s map draws none of: an experiment. */
  isGrassed: boolean;
};

/**
 * What the renderer holds on the GPU, and what the GPU's own memory holds and allows.
 *
 * A frame report carries the totals alone; the reserve and the sections, which walk every allocation, come only in a
 * memory report asked for with its sections.
 */
export type RenderMemoryReport = {
  /**
   * Bytes of the GPU's own memory, of it what the system lets this process hold now, and what the process holds there,
   * everything counted (DLSS's and the driver's with the renderer's); none where the backend or driver says nothing.
   */
  total: number | null;
  budget: number | null;
  used: number | null;
  /**
   * Bytes allocated for everything the renderer made, textures, buffers and targets of every viewport; none where the
   * backend counts none.
   */
  allocated: number | null;
  /**
   * Buffers and textures the renderer holds, so one a level leaves behind shows as a count that does not come back
   * down; none where the backend counts none.
   */
  resources: number | null;
  /** Bytes the GPU allocator reserved in its blocks; none in a frame report and where the backend reports none. */
  reserved: number | null;
  /** The most allocated at any report or ask since the renderer started; none where the backend counts none. */
  peakAllocated: number | null;
  /**
   * What it holds allocated by the names the resources were made under, the largest first; none listed in a frame
   * report and where the backend reports none.
   */
  sections: Array<RenderMemorySection>;
  /** What the streaming pools of the levels' textures and sectors hold; none before their first sweep. */
  texturePool: RenderStreamingPoolReport | null;
  geometryPool: RenderStreamingPoolReport | null;
};

/** A share of what the GPU allocator holds allocated: the resources made under one name, their bytes and how many. */
export type RenderMemorySection = {
  /** The name the resources were made under, their trailing number dropped; what the largest leave over is "Other". */
  name: string;
  bytes: number;
  count: number;
};

/**
 * What a view's spot meter read at its centre, a square of nine texels a side averaged: the light there, what it was
 * exposed by, and what the G-buffer holds of the surfaces under it.
 */
export type RenderMeterReading = {
  /**
   * The scene's luminance at the spot before its exposure, in the units its light is drawn in: cd/m² under the
   * physical light.
   */
  luminance: number | null;
  /** Stops the exposed spot stands above middle grey, 0.18; below it where negative. */
  stops: number | null;
  /** The scale the frame's light was exposed by. */
  exposure: number | null;
  /** The exposure value at ISO 100 a reflected-light meter would read at the spot, where the lighting is linear. */
  ev100: number | null;
  /** The surfaces' albedo luminance read as linear light (sRGB decoded); none where the spot holds only sky. */
  albedo: number | null;
  /** The surfaces' gloss, as the G-buffer keeps it. */
  gloss: number | null;
  /** The luminance of the diffuse light the sun and the lamps accumulated over the surfaces. */
  diffuse: number | null;
  /** The specular the sun and the lamps accumulated over the surfaces. */
  specular: number | null;
  /** Metres from the camera to the surfaces, along its view. */
  distance: number | null;
};

/** Which bloom the frame draws, and the mip-chain bloom's strengths; the engine bloom's own come with the look. */
export type RenderMipChainBloomSettings = {
  mode: RenderBloomMode;
  /** The power the finished frame is raised to before it blooms: the higher, the brighter a part must be to glow. */
  threshold: number | null;
  /** How bright the bloom is tonemapped. */
  exposure: number | null;
  /** How far apart each halving size's reads are spread, in its texels: the bloom's width. */
  blur: number | null;
  /** How saturated the bloom's colour is: one as it is, none grey. */
  vibrance: number | null;
  /** How much the sky blooms, against the rest of the frame. */
  sky: number | null;
};

/**
 * A picture asked of a viewport of the one object its scene holds: cut out of its background, turned as asked, and
 * fitted to `width` by `height` pixels by what is seen of it rather than by its bounds.
 */
export type RenderObjectCapture = {
  /**
   * A sphere holding all the object shows, in renderer space: how far the viewer stands follows its radius, so a
   * loose one flattens the perspective and fits less finely.
   */
  center: [number | null, number | null, number | null];
  radius: number | null;
  /** Degrees the viewer stands around the vertical from the object's renderer `+z`, towards its `+x`. */
  yaw: number | null;
  /** Degrees the viewer stands above the object's middle. */
  pitch: number | null;
  /** Degrees the object is turned counter-clockwise on the picture. */
  roll: number | null;
  /**
   * Degrees of the lens that just holds the sphere, setting the perspective whatever the picture is fitted to; zero
   * for parallel rays.
   */
  fieldOfView: number | null;
  /** Seconds into the object's texture animations it is taken at, which stand still there. */
  time: number | null;
  /** The picture's pixels across and down. */
  width: number;
  height: number;
  /** The share of the picture kept empty along each edge, under a half. */
  margin: number | null;
  /** Times over on each side the picture is drawn before it is reduced to its pixels. */
  supersampling: number;
  /** Frames the picture is drawn before the one kept, for what builds over frames to settle. */
  settleFrames: number;
  /**
   * How its textures are sampled, whatever the renderer samples its viewports' with. How finely they load is their
   * scene's to say (`RenderAssetSource::get_texture_lod`).
   */
  textureFiltering: RenderTextureFiltering;
  look: RenderObjectLook;
};

/**
 * A studio light on a captured object, standing about its picture rather than the object, so turning the object keeps
 * the light where it was: so far away it lights the whole object alike.
 */
export type RenderObjectLight = {
  /** Degrees counter-clockwise around the picture the light stands at, zero its right, ninety its top. */
  angle: number | null;
  /**
   * Degrees towards the viewer it is raised from the picture's plane: ninety from the viewer's eye, below zero from
   * behind the object.
   */
  elevation: number | null;
  /** Zero for a light switched off. */
  intensity: number | null;
  color: [number | null, number | null, number | null];
};

/**
 * How a captured object is lit and developed: a studio's three lights over a uniform ambient, how its surfaces shade
 * each other, and how the picture is graded. It takes nothing from the viewport, so one look draws one picture
 * wherever it is drawn.
 */
export type RenderObjectLook = {
  /** The main light, the only one casting shadows. */
  key: RenderObjectLight;
  /** What lifts the shadows the key light leaves. */
  fill: RenderObjectLight;
  /** What draws the object's edge out of the background. */
  rim: RenderObjectLight;
  ambientIntensity: number | null;
  ambientColor: [number | null, number | null, number | null];
  /** How much of the light the object's surfaces bounce onto each other is added, zero for none. */
  bounce: number | null;
  /**
   * How strongly the object's surfaces reflect the light panels of a studio about the viewer, beside its lights: one
   * as a photographer's would, zero for none.
   */
  reflections: number | null;
  /** Metres around a point that what stands there darkens it from. */
  occlusionRadius: number | null;
  /** How dark that goes, zero for not at all. */
  occlusionStrength: number | null;
  /** Whether the light is computed in linear light, or in the display values the engine lights in. */
  colorSpace: RenderColorSpace;
  /** What linear light is shown through. */
  displayTransform: RenderDisplayTransform;
  /** How linear light is graded before it is shown, one leaving each. */
  contrast: number | null;
  saturation: number | null;
  /**
   * How much the picture's detail is crispened once it is reduced to its pixels, zero for none: no part of the live
   * view, which is drawn at the viewport's.
   */
  sharpness: number | null;
  /**
   * How many times as strong additive glow, which covers nothing, is kept: one as bright as it adds over black, more
   * for a glow that still shows over a light background.
   */
  glow: number | null;
};

/** Every `kind` the `RenderOverlay` union is told apart by, so a switch or a comparison names one. */
export enum ERenderOverlay {
  /** Line segments in renderer space, `width` CSS pixels wide, each with a colour at either end. */
  LINES = "lines",
  /** A disc in the sky where the light comes from, `size` CSS pixels across, following the camera and the lighting. */
  SUN = "sun",
  /** Points in renderer space, drawn as discs of one colour `size` CSS pixels across wherever they stand. */
  POINTS = "points",
  /** Every skinned model's bones as segments `width` CSS pixels wide, child to parent, following its pose. */
  SKELETON = "skeleton",
}

/**
 * A helper drawn over a viewport's frame, unlit, as the raw colours it names. Sizes are CSS pixels, which the
 * viewport's layout scale (`RenderViewportLayout::scale`) turns into device pixels, so they read alike on every
 * display; the far plane leaves them whole, so they show from as far as the scene is seen.
 */
export type RenderOverlay =
  /** Line segments in renderer space, `width` CSS pixels wide, each with a colour at either end. */
  | {
      kind: "lines";
      segments: Array<RenderOverlaySegment>;
      width: number | null;
      /** Whether what the scene draws in front hides them. */
      isDepthTested: boolean;
    }
  /** A disc in the sky where the light comes from, `size` CSS pixels across, following the camera and the lighting. */
  | { kind: "sun"; color: [number | null, number | null, number | null]; size: number | null }
  /** Points in renderer space, drawn as discs of one colour `size` CSS pixels across wherever they stand. */
  | {
      kind: "points";
      positions: Array<[number | null, number | null, number | null]>;
      color: [number | null, number | null, number | null];
      size: number | null;
      /** Whether what the scene draws in front hides them. */
      isDepthTested: boolean;
    }
  /** Every skinned model's bones as segments `width` CSS pixels wide, child to parent, following its pose. */
  | {
      kind: "skeleton";
      color: [number | null, number | null, number | null];
      width: number | null;
      /** Whether what the scene draws in front hides them. */
      isDepthTested: boolean;
    };

/** One line segment of an overlay: its two ends in renderer space, and the raw colour at each. */
export type RenderOverlaySegment = {
  ends: [[number | null, number | null, number | null], [number | null, number | null, number | null]];
  colors: [[number | null, number | null, number | null], [number | null, number | null, number | null]];
};

/**
 * What the page shows where it is transparent around its viewports: the boxes painting there, and the gradient laid
 * over some of them.
 */
export type RenderPageBackdrop = {
  /** Outermost first, each painted over the ones before it; the first fills the window whatever its box. */
  planes: Array<RenderPagePlane>;
  gradient: RenderPageGradient | null;
};

/** A linear gradient over a box of the page, as CSS `linear-gradient(angle, from, to)` paints it over a colour. */
export type RenderPageGradient = {
  /** The box it is painted over, in device pixels of the window's client area. */
  rect: RenderRect;
  /** Degrees clockwise from pointing up, as CSS states a gradient's angle. */
  angle: number | null;
  /** Its first and last colours, sRGB channels and alpha from 0 to 1. */
  from: [number | null, number | null, number | null, number | null];
  to: [number | null, number | null, number | null, number | null];
};

/** A box of the page painting a background under a viewport, which the renderer paints in its place. */
export type RenderPagePlane = {
  /** The box its background shows in, cut to the boxes clipping it, in device pixels of the window's client area. */
  rect: RenderRect;
  /**
   * The radii its corners are rounded by in device pixels, in CSS's order: top left, top right, bottom right, bottom
   * left.
   */
  radii: [number | null, number | null, number | null, number | null];
  color: RenderColor;
  /** Whether the page's gradient is laid over its colour. */
  hasGradient: boolean;
};

/** Whose parallax displaces the level's surfaces. */
export enum ERenderParallaxMode {
  /** The engines' own: steep parallax on a level surface whose texture asks for it, none on terrain. */
  STEEP = "steep",
  /**
   * Terrain marched over its details' heights, each layer by its own, self-shadowed towards the sun, its layers
   * blended by height.
   */
  OCCLUSION = "occlusion",
}

/** Every `ERenderParallaxMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderParallaxMode = `${ERenderParallaxMode}`;

/** How the level's surfaces are displaced by their height. */
export type RenderParallaxSettings = {
  mode: RenderParallaxMode;
  /** `r2_steep_parallax`: the engines' steep parallax on a level surface whose texture asks for it. */
  isSteep: boolean;
  /** Steps an occlusion march takes at most, looking along a surface; three looking straight down at it. */
  steps: number;
  /** Metres within which the parallax occlusion is marched, faded over the last fifth of them. */
  range: number | null;
  /** How deep the parallax occlusion reaches, in the detail's texture coordinates. */
  height: number | null;
  /** Whether an occlusion march settles where it crossed the surface by halving its last step three times. */
  isRefined: boolean;
  /** How much of the sun the parallax occlusion's own relief keeps from its hollows: none to all. */
  shadow: number | null;
  /**
   * How far a terrain's layers blend by height, the one standing highest showing through: none, the mask alone, to
   * all.
   */
  blending: number | null;
  /** How much the parallax occlusion darkens the low ground of its relief: none to its whole share. */
  cavity: number | null;
  /**
   * How deep the parallax occlusion reaches on a level surface whose texture asks for parallax, in its own texture
   * coordinates, and the metres within which it is marched there.
   */
  surfaceHeight: number | null;
  surfaceRange: number | null;
};

/** What a level's particle systems came to over the span reported. */
export type RenderParticlesReport = {
  /** Effects playing, each of a group's counted. */
  effects: number;
  /** Particles alive in them. */
  particles: number;
  /** Effects that took an update on the last frame counted, drawn or scheduled. */
  simulated: number;
  /** Effects drawn on the last frame counted. */
  drawn: number;
  /** Mean milliseconds a frame spent stepping them, on the render thread's workers. */
  simulationTime: number | null;
};

/** What one pass of a viewport's frames cost on the GPU. */
export type RenderPassCost = {
  /** The pass, as the frame names it. */
  name: string;
  /** Mean GPU milliseconds a frame over the report's span, a frame it did not run in counting nought. */
  gpuTime: number | null;
};

/** How much of a pool of records a frame used: entries held, and entries it has room for before it grows. */
export type RenderPoolUse = {
  used: number;
  capacity: number;
};

/** How the falling rain is drawn. */
export enum ERenderRainDropsMode {
  /** The engine's streaks: its rain texture tinted by the weather's rain colour. */
  STREAKS = "streaks",
  /**
   * Thin drops falling slower where the camera looks, each bending a blurred copy of the scene behind it and lit by a
   * glint of the light about it and the sky's brightness, and splashes bending what they land on.
   */
  REFRACTIVE_DROPS = "refractiveDrops",
}

/** Every `ERenderRainDropsMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderRainDropsMode = `${ERenderRainDropsMode}`;

/** Whether puddles gather on the ground when it rains, over the engine's own wetting of the surfaces either way. */
export enum ERenderRainMode {
  /** The engine's own wetting alone: splashes and running water near the camera, wet only while it rains. */
  WET_SURFACES = "wetSurfaces",
  /**
   * Puddles gathering on flat, low terrain over the engine's own wetting, filling with the rain and draining after,
   * their water reflecting as the reflections trace.
   */
  PUDDLES = "puddles",
}

/** Every `ERenderRainMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderRainMode = `${ERenderRainMode}`;

/**
 * How rain falls and wets the frame's surfaces: the engine's streaks or refracting drops, the engine's own wetting,
 * and whether puddles gather over it, with their strengths.
 */
export type RenderRainSettings = {
  mode: RenderRainMode;
  /** How the rain falls, apart from how it wets. */
  drops: RenderRainDropsMode;
  /** Metres across the square about the camera the refracting drops fall over, thinning out past 15 metres. */
  dropSquare: number | null;
  /**
   * Metres across the ground out to which the refracting drops' rings ripple water and puddles, fading over the
   * last fifth.
   */
  ringDistance: number | null;
  /** How strongly the refracting drops' rings ripple water and puddles, of their designed strength. */
  ringStrength: number | null;
  /** How wide the refracting drops' rings spread and how long their waves are, of their designed size. */
  ringSize: number | null;
  /** How many puddles the level's sites hold: none at nought, about seven in ten at one, nearly all at two. */
  puddles: number | null;
  /** How much of a reflection a puddle takes at most. */
  reflectivity: number | null;
  /** How strongly rain ripples wet surfaces and puddles. */
  ripples: number | null;
  /**
   * How many times the game's own pace the level wets, dries and fills and drains its puddles at: one as the game
   * does, more to see a rain's course in moments.
   */
  pace: number | null;
  /** Metres out to which puddles are drawn, fading over the last sixth. */
  distance: number | null;
  /**
   * Whether the puddles fill the relief where the parallax occlusion marches the ground: water in its hollows first,
   * and the puddles' shores along them.
   */
  isReliefFlooded: boolean;
};

/** Which of DLSS ray reconstruction's models denoises and upscales: NVIDIA's pick, or one for every quality. */
export enum ERenderRayReconstructionPreset {
  /**
   * NVIDIA's pick, which a driver update may change; E under linear lighting, whose dark foliage against a bright
   * sky F breaks into red, green and blue blotches and whose sun glint on water D holds for seconds once it moves.
   */
  DEFAULT = "default",
  /** DLSS 4's transformer model, the one games ship. */
  D = "d",
  /** A further model of DLSS 4's, which NVIDIA's guides do not describe. */
  E = "e",
  /** DLSS 4.5's second-generation transformer model, NVIDIA's pick now. */
  F = "f",
}

/** Every `ERenderRayReconstructionPreset` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderRayReconstructionPreset = `${ERenderRayReconstructionPreset}`;

/** A rectangle of a window's client area, in device pixels from its top left corner. */
export type RenderRect = {
  x: number;
  y: number;
  width: number;
  height: number;
};

/** What a glossy surface reflects: the sky's cube alone, or what the frame shows where a ray finds it. */
export enum ERenderReflectionMode {
  /** The engine's own: the irradiance cube along the reflection, weighed by the surface's gloss. */
  CUBE_MAP = "cubeMap",
  /**
   * Screen-space reflections: each glossy pixel blended towards what its reflected ray meets over the frame's depth,
   * by its gloss and a Fresnel term, towards the cube where the ray meets nothing.
   */
  SCREEN_SPACE = "screenSpace",
}

/** Every `ERenderReflectionMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderReflectionMode = `${ERenderReflectionMode}`;

/**
 * How fine the reflection probe is, the level around the camera a reflection reads where it meets nothing on the
 * screen: texels a side of each of its six faces. Finer is sharper far reflections for more memory and a larger face
 * drawn and resolved each frame.
 */
export enum ERenderReflectionProbeResolution {
  /** 256 texels a side: 12 MB, a soft probe. */
  R256 = "r256",
  /** 512 texels a side: 50 MB, a seventh of the frame's detail at the default field of view. */
  R512 = "r512",
  /** 1,024 texels a side: 200 MB, a planar reflection's spend. */
  R1024 = "r1024",
}

/** Every `ERenderReflectionProbeResolution` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderReflectionProbeResolution = `${ERenderReflectionProbeResolution}`;

/**
 * What the frame reflects, in three parts: the surfaces' screen-space reflections (the ground, puddles, wet and glossy
 * surfaces), the refractive water's own reflection of the screen (rivers and lakes), and the ray trace both take what
 * the screen misses from.
 */
export type RenderReflectionSettings = {
  /** The surfaces' reflections: the engine's sky cube alone, or traced over the screen. */
  mode: RenderReflectionMode;
  /** What scales the specular's share of what a surface reflects, one as its material reflects. */
  intensity: number | null;
  /** Metres a reflection ray goes at most, the surfaces' and the water's traces alike. */
  distance: number | null;
  /**
   * Metres out to which the rain wets the ground's gloss for the rays to trace, fading over the last fifth; the
   * engine alone wets it over 25 m.
   */
  reach: number | null;
  /** The size the surfaces' rays are traced at. */
  traceSize: RenderTraceSize;
  /** Cells of the depth pyramid a surface's ray crosses at most, half of them for a rough one. */
  steps: number;
  /** How fine the reflection probe a ray meeting nothing on the screen reads is. */
  probe: RenderReflectionProbeResolution;
  /**
   * How far the sky's highlights are scaled at its white as light for the traced reflections, one as the engine's sky
   * picture shows them.
   */
  skyGain: number | null;
  /**
   * The roughness past which a surface is not traced and reflects the prefiltered sky alone, the traced reflection
   * fading into it over the last third: 0.6 by default, 0.4 as Unreal's Lumen traces.
   */
  traceRoughness: number | null;
  /**
   * Whether a dry level's surfaces are traced where they show little of what they reflect, a dielectric's 4%; off,
   * they reflect the prefiltered sky alone until the rain wets them, and only metal and glass-like surfaces trace.
   */
  isDryTraced: boolean;
  /**
   * Whether each quad of traced pixels takes rays by what it shows, as Battlefield V's and AMD's SSSR's budgets do:
   * every pixel where a bright, sharp reflection or a puddle stands, two where it is dim or blurred, one where both or
   * rough, the rest filled from their neighbours; off, every traced pixel walks its own ray.
   */
  isRayBudgeted: boolean;
  /**
   * Whether the refractive water reflects the screen; off, it reflects the sky cube alone and keeps the rest of its
   * look.
   */
  isWaterReflected: boolean;
  /** Steps the water's reflection marches over the screen. */
  waterSteps: number;
  /**
   * Whether a ray the screen does not answer is traced against the level's static geometry by hardware ray query,
   * its hit lit, in place of the sky: the surfaces' while they are drawn, the water's while it reflects; a device
   * without ray queries reflects the sky.
   */
  isTraced: boolean;
  /**
   * Frames a pixel the screen does not answer waits between its traced rays, the last answer held between. Every
   * interval trades how soon a reflection refreshes against the rays traced a frame, none advised over another.
   */
  traceInterval: number;
  /**
   * Whether, while traced, the water traces every pixel every frame, hitting grass cards within their reach, with the
   * screen answering only plants beyond them.
   *
   * This reflects what the screen cannot show (a cable's lit side, a pipe's underside, reed blades) at a ray per water
   * pixel per frame plus a frame-sized request list. Off, the screen answers first and the trace takes its misses on
   * its turns.
   */
  isWaterFullyTraced: boolean;
};

/**
 * The refractive water's strengths: what lies under it refracted, clouded with depth, the scene reflected,
 * bordered softly.
 */
export type RenderRefractiveWaterSettings = {
  /** How far its waves move what lies under it. */
  refraction: number | null;
  /** How deep it clears before it clouds into its colour. */
  turbidity: number | null;
  /** Metres of depth over which its edge fades into what lies under it. */
  softBorder: number | null;
  /** How much of its reflection it shows by the fresnel; none draws no reflection. */
  reflectivity: number | null;
  /** How far its reflection is blurred. */
  reflectionBlur: number | null;
  /** How much noise mixes the clear reflection into the blurred one. */
  blurNoise: number | null;
  /** How much of its colour the reflection keeps, one all of it, none grey. */
  vibrance: number | null;
  /** How bright the sun's highlight on it is. */
  specular: number | null;
  /** How bright the light it gathers onto its bottom is. */
  caustics: number | null;
  /** How high its waves stand in its parallax; none draws it flat. */
  parallaxHeight: number | null;
  /** How strongly rain ripples it; none skips them. */
  ripples: number | null;
  /** What every scroll of its maps is multiplied by, one as designed; none stills it. */
  flow: number | null;
  /**
   * How much of its pace it keeps in still air, one as designed; none stills it while no
   * wind blows.
   */
  calmFlow: number | null;
  /**
   * How far it breaks its maps' repeat: its second layer tiled apart from the first, a broad layer faded in with
   * distance, and its colour's read bent and mixed with a second; none draws a single repeat.
   */
  variation: number | null;
};

/** A numbered retain that keeps the renderer's GPU started while no viewport draws. */
export type RenderRetainId = number;

/**
 * How much smaller than the viewport the scene is drawn and then upscaled: the upscalers' quality modes, by the ratio
 * of the viewport's side to the drawing's.
 */
export enum ERenderScale {
  NATIVE = "native",
  /** 1.3: about three quarters of each side, between drawing whole and Quality. */
  ULTRA_QUALITY = "ultraQuality",
  /** 1.5: two thirds of each side. */
  QUALITY = "quality",
  /** 1.7. */
  BALANCED = "balanced",
  /** 2: half of each side. */
  PERFORMANCE = "performance",
  /** 3: a third of each side. */
  ULTRA_PERFORMANCE = "ultraPerformance",
}

/** Every `ERenderScale` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderScale = `${ERenderScale}`;

/**
 * How a screenshot of a viewport is drawn: its finished frame whole, without its overlays or its selection's outline,
 * and its level objects' helpers over it where `is_helped`, as its window draws them.
 */
export type RenderScreenshot = {
  isHelped: boolean;
};

/**
 * What of a viewport's level is selected, and the colour it is marked in: outlined where it is drawn, and a spawned
 * object boxed too.
 */
export type RenderSelection = {
  target: RenderSelectionTarget;
  /** sRGB from 0 to 1. */
  color: [number | null, number | null, number | null];
};

/** Every `kind` the `RenderSelectionTarget` union is told apart by, so a switch or a comparison names one. */
export enum ERenderSelectionTarget {
  /** An object the level's spawn places, by its index among them. */
  SPAWN = "spawn",
  /**
   * A surface the level compiled: one place of a sector's instanced mesh, or the sector's baked geometry of one shader
   * table entry.
   */
  SURFACE = "surface",
}

/** One thing of a level a selection names, as a pick names it. */
export type RenderSelectionTarget =
  /** An object the level's spawn places, by its index among them. */
  | { kind: "spawn"; object: number }
  /**
   * A surface the level compiled: one place of a sector's instanced mesh, or the sector's baked geometry of one shader
   * table entry.
   */
  | { kind: "surface"; sector: number; shaderId: number; mesh: number | null; place: number | null };

/**
 * A run of consecutive frames asked of a viewport, drawn on a clock of its own a fixed step apart from a set time, so
 * two sequences from the same time draw the same scene however long their frames take; each read back whole as a
 * screenshot is, with its G-buffer's flags.
 *
 * Its first frame restarts what the view carries from frame to frame (the wind's drift, the temporal resolve's
 * history and jitter), so what it draws depends on its own frames alone. A reference sequence draws each frame's time
 * `temporal_samples` times over, its clock held, at as many places of the resolve's jitter, unresolved and at the
 * viewport's own size: what a perfect temporal resolve converges to at that time, once averaged.
 */
export type RenderSequenceCapture = {
  /** The scene's seconds, since its level began opening, its first frame is drawn at. */
  at: number | null;
  /** Seconds between its frames. */
  step: number | null;
  /** Frames drawn before the first read back, for what builds over frames to settle from its restart. */
  warmUpFrames: number;
  /** Frames read back, one after another. */
  frames: number;
  /** Samples each frame read back is drawn at for a reference; none for the frames as the view resolves them. */
  temporalSamples: number | null;
};

/** What every viewport of the renderer draws with. */
export type RenderSettings = {
  frameRate: RenderFrameRate;
  /** NVIDIA Reflex Low Latency for a low-latency window's frames, which the frame rate's limit holds either way. */
  lowLatency: RenderLowLatency;
  /** Whether each pass of a frame is timed on the GPU, where the device writes timestamps. */
  isGpuTimed: boolean;
  /** Where the render thread and the pool its encode groups record on may run. */
  threadAffinity: RenderThreadAffinity;
  /** Which of the frame graph's mechanisms the frames compile with. */
  graph: RenderGraphSettings;
  /**
   * The graphics API to draw with, none for the first that starts; one that cannot start falls back to the first that
   * does, and `XRF_RENDER_BACKEND` overrides it.
   */
  backend: RenderBackend | null;
  /**
   * The GPU to draw on, one of the machine's adapters its host lists (`RenderGpu::LIST`), none for the one the backend
   * picks automatically (its high-performance adapter); one the backend does not have falls back to automatic.
   */
  gpu: RenderGpu | null;
  /**
   * Milliseconds of GPU time each frame gives at least the work drawn once in so many frames that may wait: the
   * shadows' cascades and faces, the top-down maps, the reflection probe's faces, the sky's refill. A frame held to a
   * cap or the display's refresh gives it what headroom it leaves, up to `RENDER_TIME_SLICE_MOST`.
   */
  timeSliceBudget: number | null;
  /**
   * How the level's surfaces sample their textures, which every viewport shares but one showing an object's picture
   * (`RenderObjectCapture::texture_filtering`).
   */
  textureFiltering: RenderTextureFiltering;
  /**
   * `texture_lod`, nought to four: how much coarser than stored the textures load, the engine's texture quality,
   * which every viewport shares but for a source saying its own (`RenderAssetSource::get_texture_lod`).
   */
  textureLod: number;
  /** How much GPU memory the levels' textures and geometry may hold, what no level uses any more kept within it. */
  streamingPools: RenderStreamingPools;
};

/**
 * How far a viewport's view of its scene has caught up with the cuts its camera's host numbered
 * (`WorldHostView::cut`), sent as `RenderViewportEvent::Settle` as it changes.
 *
 * A host covering a cut waits for `settled` to reach that cut's number: the frame that cut drew, its caches whole, its
 * scene ready, and so no frame of the place before. An earlier cut settling never reaches it. A scene newly shown
 * starts with none settled, so a level shown anew has settled once `settled` is past none. While `is_hidden`, no frame
 * of the view is drawn and nothing settles: a host waits on readiness alone, as nobody sees the view, and the first
 * frame drawn after is drawn as a cut, as the jumps a view skips are counted.
 */
export type RenderSettleReport = {
  /** The scene it reports on, as showing the level named it. */
  scene: number;
  /**
   * The latest numbered cut a frame drew every cache whole after, none owing work to a later frame, with every part of
   * its scene ready (`RenderLoadReport::is_ready`); 0 before any.
   */
  settled: number;
  /**
   * Whether no frame of the view is drawn now: its window hidden, as one covered by others is on macOS, or the view
   * laid out nowhere.
   */
  isHidden: boolean;
};

/**
 * The sun's shadow: cascades of maps, each a square of the level seen from the sun, drawn through the static draws
 * and sampled by the sun's light. The engine's are three, 20, 40 and 160 metres across, at 2048 texels
 * (`render_phase_sun.cpp`, `r2_smap_size`).
 */
export type RenderShadowSettings = {
  isEnabled: boolean;
  /** Each cascade's width in metres, nearest first; as many cascades as widths, at most four. */
  cascades: Array<number | null>;
  /** Texels each cascade's map is across. */
  resolution: number;
  /** Filter reach in texels each way: zero for the four around the point, one for a 3x3. */
  filter: number;
  /** How far a point is moved along its normal before it is compared, in texels of its cascade. */
  bias: number | null;
  /** How far in from a cascade's edge, as a share of its width, the next cascade is mixed in. */
  blend: number | null;
  /**
   * Whether cascade `n` is drawn at most every `2^n` frames, the far ones sharing frames the near one does not, and
   * the farther cascades' sway sweeps drawn on frames of their own, in larger runs, rather than every frame.
   */
  isStaggered: boolean;
  /**
   * Times a second each cascade redraws its swaying trees at most, nearest first, one past the list taking the last:
   * fewer to redraw them less, their shadows then stepping between the sway's poses. A redraw is spread over the
   * frames of its interval, a run of rows on each of the cascade's turns.
   */
  swayRates: Array<number | null>;
  /**
   * How many of the nearest cascades redraw their trees as they sway: all four by default, fewer to keep the farther
   * ones' trees as they were last drawn, as engines stop animating distant foliage's shadows.
   */
  swayCascades: number;
  /**
   * The contact shadows: the sun's under the cascades, drawn only while the cascades are, and the local lights',
   * drawn whether the cascades are or not.
   */
  contact: RenderContactShadowSettings;
};

/**
 * What of a scene a view shows, each feeding which passes its frame graph declares: the sky and what crosses it, the
 * fog, the sun's flares and shafts, the wall marks, the particles, and the surfaces that cut out or blend.
 */
export type RenderShowFlags = {
  /** Whether the weather's sky is drawn behind the level, rather than a plain backdrop. */
  isSkyVisible: boolean;
  /** Whether the weather's clouds cross the sky. */
  isClouded: boolean;
  /** Whether the distance fades into the sky's haze rather than into the sky itself. */
  isSkyHazed: boolean;
  /** Whether the weather's fog hides the distance. */
  isFogged: boolean;
  /**
   * Whether the sun's lens flares are drawn over the frame, `disable_lens_flare 0`; its sprite and gradient are drawn
   * either way.
   */
  isLensFlared: boolean;
  /**
   * Whether the sun's light shafts are drawn through its shadow, `r2_sun_shafts` (`r2_sunshafts_mode volumetric` on
   * the extended engine) at its highest quality.
   */
  isSunShafted: boolean;
  /** Whether the level's wall marks are laid over its surfaces. */
  isWallmarked: boolean;
  /** Whether the level's particle systems play and draw. */
  isParticled: boolean;
  /** Whether surfaces cut out and blend as their shaders ask, or draw solid. */
  isAlphaVisible: boolean;
  /**
   * Whether calibration props stand ahead of where the camera stood when they were first shown: a grey sphere of a
   * grey card's albedo, a white one, a metal mirror and a colour chart, lit as the level's surfaces are.
   */
  isCalibrationVisible: boolean;
};

/** How full a level's static draws' pools are, and what the camera's cull kept and occlusion hid. */
export type RenderStaticReport = {
  /** Slots, a draw each. */
  slots: RenderPoolUse;
  /** Places static draws stand in. */
  places: RenderPoolUse;
  /** Rows the instance cull tests, a spawned model's place each. */
  rows: RenderPoolUse;
  /** Impostors of clumps of trees. */
  lods: RenderPoolUse;
  /** Clusters static draws are made of. */
  clusters: RenderPoolUse;
  /** Movable spawned objects, drawn every frame outside the scene caches. */
  movableObjects: number;
  /** Entries the camera's visible list held, of the room it has. */
  surfaceList: RenderPoolUse;
  /** Indirect draws the camera's static batches issue a frame. */
  commands: number;
  /** Clusters the camera kept, and their triangles. */
  keptClusters: number;
  keptTriangles: number;
  /** Clusters the frustum kept and the depth hid, and their triangles. */
  occludedClusters: number;
  occludedTriangles: number;
};

/**
 * What one of the renderer's streaming pools holds (`RenderStreamingPools`), as a texture streaming pool's stats tell
 * it: its size, all it holds, and of that what no level uses any more, kept for a level asked again.
 */
export type RenderStreamingPoolReport = {
  /** Bytes it may hold, as set or sized from the driver's budget. */
  size: number;
  /** Bytes it holds, in use and released. */
  held: number;
  /**
   * Bytes of what it holds that no level uses: the textures no scene samples, the sectors of the scenes the world
   * released.
   */
  released: number;
};

/**
 * How much GPU memory the levels' streamed data may hold, as texture streaming pools size it: what no level uses any
 * more is kept within it for a level asked again, the oldest let go first once it is passed or the GPU runs short.
 * What a level shown or kept loaded uses is never let go, so the levels in use may hold more.
 */
export type RenderStreamingPools = {
  /**
   * Mebibytes the level textures may hold, or none to size it from the GPU: half the memory its driver
   * budgets, at least `TEXTURES_FLOOR`.
   */
  textures: number | null;
  /**
   * Mebibytes the levels' sector geometry may hold, or none to size it from the GPU: a twelfth of the memory its
   * driver budgets, at least `GEOMETRY_FLOOR`.
   */
  geometry: number | null;
};

/** How the sun's light shafts are drawn, beside the view's switch for them. */
export type RenderSunShafts = {
  /**
   * Steps along a ray `accum_volumetric_sun` takes, within `STEPS_RANGE`; the engines' `r2_sunshafts_quality` steps
   * 20, 20 and 40 on the vanilla engine, 15, 25 and 30 on the extended one.
   */
  steps: number;
  /** `r2_sunshafts_min`, from zero to a half: the floor the keyframes' density is lifted from; zero draws it as it is. */
  minimum: number | null;
};

/** What colour a surface's albedo is drawn with. */
export enum ERenderSurfaceColor {
  /** Its own textures. */
  TEXTURED = "textured",
  /** One grey for every surface, so the shapes and the light read alone. */
  CLAY = "clay",
  /** A tint of its shader table entry, which tells neighbouring surfaces apart. */
  SHADER = "shader",
}

/** Every `ERenderSurfaceColor` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderSurfaceColor = `${ERenderSurfaceColor}`;

/** How a level's terrain lays its detail textures over its ground. */
export type RenderTerrainSettings = {
  /** Whether the details repeat as the engines lay them or are varied by hex tiling, whose hexagons the rest shape. */
  tiling: RenderTerrainTiling;
  /**
   * How small the varied tiling's hexagons are, its grid's rate: at two its corners stand about a seventh of a
   * detail's repeat apart, small enough that the copies' shifts scatter a fine repeated feature rather than move whole
   * rows of it.
   */
  scale: number | null;
  /**
   * How far each copy turns, from not at all to up to a half turn either way. The details carry light and shade
   * painted in, which a turned copy turns with it: even a fifth mottled Zaton's crater with hexagons lit from
   * different sides (2026-10-30), so none by default.
   */
  rotation: number | null;
  /**
   * How sharply the copies meet, the corners' nearness raised to it: lower blends them over wider seams, softer and
   * blurrier; higher keeps each copy whole to a crisp seam. Seven is the hex tiling demo's.
   */
  sharpness: number | null;
};

/** How a terrain's four detail textures repeat across the ground. */
export enum ERenderTerrainTiling {
  /** The engines' own: each detail repeating as a grid, every few metres the same. */
  ENGINE = "engine",
  /**
   * Hex tiling (Mikkelsen, "Practical Real-Time Hex-Tiling", JCGT 2022): each detail read in three randomly offset and
   * turned copies blended over a grid of hexagons, so no repeat lines up with the next.
   */
  HEX_TILING = "hexTiling",
}

/** Every `ERenderTerrainTiling` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTerrainTiling = `${ERenderTerrainTiling}`;

/**
 * How a level's surfaces sample their textures: trilinear, or anisotropic at up to a number of samples along the
 * direction a texture is seen squashed, which keeps ground and walls seen at grazing angles sharp.
 */
export enum ERenderTextureFiltering {
  TRILINEAR = "trilinear",
  ANISOTROPIC2 = "anisotropic2",
  ANISOTROPIC4 = "anisotropic4",
  ANISOTROPIC8 = "anisotropic8",
  ANISOTROPIC16 = "anisotropic16",
}

/** Every `ERenderTextureFiltering` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTextureFiltering = `${ERenderTextureFiltering}`;

/** What of a viewport's scene samples a texture. */
export enum ERenderTextureGroup {
  /** The static surfaces: the level's geometry and what stands on it. */
  SURFACES = "surfaces",
  /** The grass's tufts, and none of the surfaces. */
  GRASS = "grass",
}

/** Every `ERenderTextureGroup` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTextureGroup = `${ERenderTextureGroup}`;

/** What became of one texture reference a viewport's scene samples. */
export type RenderTextureReport = {
  reference: string;
  state: RenderTextureState;
  /** What of the scene samples it. */
  group: RenderTextureGroup;
};

/** Every `kind` the `RenderTextureState` union is told apart by, so a switch or a comparison names one. */
export enum ERenderTextureState {
  LOADING = "loading",
  /** Held for what reads it, unread until something does: a terrain's heights while no parallax marches them. */
  NOT_RESIDENT = "notResident",
  LOADED = "loaded",
  /** Its reference resolved to no file. */
  MISSING = "missing",
  /** Its file could not be read or laid out, and why. */
  FAILED = "failed",
}

/** Where one texture a viewport's scene samples stands. */
export type RenderTextureState =
  | { kind: "loading" }
  /** Held for what reads it, unread until something does: a terrain's heights while no parallax marches them. */
  | { kind: "notResident" }
  | {
      kind: "loaded";
      width: number;
      height: number;
      levels: number;
      /** The file's own layout, as the textures explorer names it. */
      layout: string;
      /** Whether it was expanded to eight bits a channel rather than uploaded as stored. */
      isExpanded: boolean;
    }
  /** Its reference resolved to no file. */
  | { kind: "missing" }
  /** Its file could not be read or laid out, and why. */
  | { kind: "failed"; reason: string };

/**
 * Where the renderer's frame threads may run: the render thread and the pool its encode groups record on, which share
 * a frame's trackers and reference counts and pay most for them where those cache lines move between caches.
 */
export enum ERenderThreadAffinity {
  /**
   * On the cores the machine's topology suits: its fastest class's cores under one last-level cache, as one CCD of a
   * Ryzen with several or a hybrid Intel's performance cores. Anywhere where every core shares one cache and class, or
   * where those are too few to record a frame on.
   */
  AUTO = "auto",
  /** Anywhere the operating system schedules them. */
  OFF = "off",
}

/** Every `ERenderThreadAffinity` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderThreadAffinity = `${ERenderThreadAffinity}`;

/** Where a view's frame is tonemapped. */
export enum ERenderTonemapMode {
  /** The engine's own: combine tonemaps the lit scene, and every forward pass after it draws tonemapped colour. */
  COMBINE = "combine",
  /**
   * The scene held as linear light at its exposure through every pass and the resolve, the engine's curve applied
   * once by the window pass at the viewport's size, as an upscaler wants its input.
   */
  OUTPUT = "output",
}

/** Every `ERenderTonemapMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTonemapMode = `${ERenderTonemapMode}`;

/** The size a reflection is traced at, of the frame's: half each way, a ray for every four pixels, or full. */
export enum ERenderTraceSize {
  HALF = "half",
  FULL = "full",
}

/** Every `ERenderTraceSize` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTraceSize = `${ERenderTraceSize}`;

/**
 * What the scene is drawn at, a share of the viewport upscaled to it, how sharply the upscaled frame is finished,
 * which model DLSS upscales with, whether DLSS reconstructs rays as it upscales, and with which model.
 */
export type RenderUpscalingSettings = {
  scale: RenderScale;
  /** RCAS's sharpness while upscaled or resolved temporally, from none to its most. */
  sharpening: number | null;
  dlssPreset: RenderDlssPreset;
  /**
   * DLSS ray reconstruction in super resolution's place: one network denoising and upscaling the frame over its
   * surfaces' guides, where the GPU has it and the scene holds linear light.
   */
  isRayReconstructed: boolean;
  rayReconstructionPreset: RenderRayReconstructionPreset;
};

/** Each of the renderer's features as a view sets it, a full set a view: one struct a feature, owned by its module. */
export type RenderViewFeatures = {
  exposure: RenderExposureSettings;
  /** Where the frame is tonemapped: in combine and each forward pass, or once by the window pass over linear light. */
  tonemap: RenderTonemapMode;
  /** What the light is computed in: the engine's display-encoded values, or linear light. */
  colorSpace: RenderColorSpace;
  /** How bright linear lighting's sources stand against each other and the day. */
  lightLevel: RenderLightLevel;
  /**
   * How much of the weather's own sun colour the physical light levels keep in the sun's hue: nought the atmosphere's
   * alone, one the weather's.
   */
  sunTint: number | null;
  /** What shows linear lighting's frame on the display. */
  displayTransform: RenderDisplayTransform;
  /** How linear lighting's frame is graded before its display transform. */
  grading: RenderGradingSettings;
  /** The engine's bloom, as the level's look sets it: a tunable. */
  bloom: RenderBloomSettings;
  /** Which bloom is drawn, and the mip-chain bloom's strengths. */
  mipChainBloom: RenderMipChainBloomSettings;
  /** How the fog is drawn beyond the weather's keys: the engine's distance fog, or the height fog. */
  fog: RenderFogSettings;
  /** Whether the sky's colour bands are smoothed. */
  debanding: RenderDebandingSettings;
  shadows: RenderShadowSettings;
  ambientOcclusion: RenderAmbientOcclusionSettings;
  /** The light the frame's surfaces bounce onto each other, searched as the ambient occlusion's settings describe. */
  indirectLight: RenderIndirectLightSettings;
  /** What glossy surfaces reflect: the sky's cube, or what the frame shows where a ray finds it. */
  reflections: RenderReflectionSettings;
  /**
   * How rain falls and wets the surfaces: the engine's streaks or refracting drops, and the engine's splashes or wet
   * surfaces and puddles that build up and dry.
   */
  rain: RenderRainSettings;
  lights: RenderLightsSettings;
  water: RenderWaterSettings;
  /** How glass is drawn: the engine's, or physically based. */
  glass: RenderGlassSettings;
  grass: RenderGrassSettings;
  /** How finely the sun's shafts step, and the extended engine's floor under their density: the weather's, a tunable. */
  sunShafts: RenderSunShafts;
  /** How the light the air scatters is drawn: the engine's shafts, or a froxel volume. */
  volumetric: RenderVolumetricSettings;
  /** How much of the static geometry draws at a distance. */
  lod: RenderLodSettings;
  /** How the frame's edges are smoothed. */
  antialiasing: RenderAntialiasing;
  /** How the level's surfaces are displaced by their height. */
  parallax: RenderParallaxSettings;
  /** How the terrain's detail textures repeat across the ground. */
  terrain: RenderTerrainSettings;
  /** The camera the resolved frame is shown through: its motion blur, depth of field, vignette, grain and aberration. */
  camera: RenderCameraSettings;
  /** What the finished frame is corrected by: the level's look's, a tunable. */
  corrections: RenderImageCorrections;
  /** How the game's console scales the sun, the hemisphere and the ambient: the level's look's, a tunable. */
  lightScales: RenderLightScales;
  /** How far the baked hemisphere darkens the ambient, zero for not at all: the view's own, a tunable. */
  hemiStrength: number | null;
  /** Whether what the last frame's depth hides is left undrawn. */
  isOcclusionCulled: boolean;
  /** Whether the opaque surfaces' depth is drawn alone ahead of their G-buffer draws, so each pixel is shaded once. */
  isDepthPrepassed: boolean;
};

/**
 * How a view shades what it shows: lit or as its albedo, filled or as its edges, what colours the surfaces, whether
 * bumps bend them, and which picture it shows.
 */
export type RenderViewMode = {
  /** Whether the scene is lit, else shown as its raw albedo. */
  isLit: boolean;
  /** Whether every static surface draws as its triangles' edges. */
  isWireframe: boolean;
  /** What colour surfaces' albedo is drawn with: their textures, clay, or their shader's tint. */
  surfaceColor: RenderSurfaceColor;
  /** Whether bump textures bend the normal. */
  isNormalMapped: boolean;
  /** Which picture the viewport shows: its frame, or one of the targets the frame was built from. */
  debugView: RenderDebugView;
  /** Whether a spot meter reads the light at the view's centre into its frame reports. */
  isMetered: boolean;
};

/**
 * What one viewport draws its scene with, split by who owns each part: what it shows, how it shades it, each
 * feature's settings, what its frame is drawn at, and an asset viewer's staging. What of the world plays is the
 * world's own.
 */
export type RenderViewOptions = {
  show: RenderShowFlags;
  mode: RenderViewMode;
  features: RenderViewFeatures;
  output: RenderViewOutput;
  asset: RenderAssetPreview;
  helpers: RenderHelperOptions;
};

/** What a view's frame is resolved at before it is put into its rectangle, and how it is upscaled to it. */
export type RenderViewOutput = {
  /** What the scene is drawn at, a share of the output, and how its upscaled frame is sharpened. */
  upscaling: RenderUpscalingSettings;
  /**
   * Device pixels the frame is resolved tall at, as wide as the viewport's shape, or `None` for the viewport's own
   * sides times `output_scale`.
   */
  outputHeight: number | null;
  /** The share of the viewport's sides the frame is resolved at while no height is asked. */
  outputScale: number | null;
};

/** Every `kind` the `RenderViewportEvent` union is told apart by, so a switch or a comparison names one. */
export enum ERenderViewportEvent {
  /** What the recent frames cost. */
  FRAME = "frame",
  /** What its frames are drawn with, as the renderer resolved what it was asked, sent as it changes. */
  APPLIED = "applied",
  /** How far its scene has loaded, sent as it changes. */
  LOAD = "load",
  /** How far its view has caught up with its camera's cuts, sent as it changes. */
  SETTLE = "settle",
  /** The renderer cannot draw this viewport, and why, sent once until it recovers. */
  FAILURE = "failure",
  /** The renderer can draw this viewport again after a failure. */
  RECOVERY = "recovery",
}

/** What the renderer tells a viewport's page. */
export type RenderViewportEvent =
  /** What the recent frames cost. */
  | { kind: "frame"; report: RenderFrameReport }
  /** What its frames are drawn with, as the renderer resolved what it was asked, sent as it changes. */
  | { kind: "applied"; report: RenderAppliedReport }
  /** How far its scene has loaded, sent as it changes. */
  | { kind: "load"; report: RenderLoadReport }
  /** How far its view has caught up with its camera's cuts, sent as it changes. */
  | { kind: "settle"; report: RenderSettleReport }
  /** The renderer cannot draw this viewport, and why, sent once until it recovers. */
  | { kind: "failure"; message: string }
  /** The renderer can draw this viewport again after a failure. */
  | { kind: "recovery" };

/** One viewport of the renderer, numbered by the renderer as it is attached. */
export type RenderViewportId = number;

/** A viewport's long job, one at a time across all viewports: a recording, a sequence, or a map or object capture. */
export enum ERenderViewportJob {
  RECORDING = "recording",
  SEQUENCE = "sequence",
  CAPTURE = "capture",
}

/** Every `ERenderViewportJob` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderViewportJob = `${ERenderViewportJob}`;

/** Where a viewport sits in its window and what the page shows around it. */
export type RenderViewportLayout = {
  /** The viewport element's rectangle, in device pixels of the window's client area. */
  rect: RenderRect;
  /** Device pixels per CSS pixel, the unit input coordinates are given in. */
  scale: number | null;
  /**
   * What the page shows where it is transparent, painted under the viewports: around them, and where one has not
   * followed a layout change yet.
   */
  backdrop: RenderPageBackdrop;
};

/** How the light the air scatters towards the camera is drawn. */
export enum ERenderVolumetricMode {
  /** The engine's own: the sun's shafts marched along each pixel's ray and the shadowed lamps' slices. */
  SHAFTS = "shafts",
  /**
   * A froxel volume: the sun and every local light scattered in one grid along the view, through their shadows, by a
   * phase function, kept over frames.
   */
  FROXELS = "froxels",
}

/** Every `ERenderVolumetricMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderVolumetricMode = `${ERenderVolumetricMode}`;

/** How the light the air scatters is drawn, and the froxel volume's strengths. */
export type RenderVolumetricSettings = {
  mode: RenderVolumetricMode;
  /** How strongly the froxel volume scatters, one as designed. */
  intensity: number | null;
  /** How far the scattered light leans towards where it was going, from none (every way alike) to nearly all. */
  anisotropy: number | null;
  /** Metres along the view the froxel volume reaches. */
  distance: number | null;
};

/** Which water a viewport draws. */
export enum ERenderWaterMode {
  /** The engine's own: `water.ps` and `waterd.ps`, reflecting the sky over the base. */
  SKY_REFLECTION = "skyReflection",
  /** The refractive water: what lies under it refracted, clouded with depth, the scene reflected, bordered softly. */
  REFRACTIVE = "refractive",
}

/** Every `ERenderWaterMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderWaterMode = `${ERenderWaterMode}`;

/**
 * The water (`water.vs`, `water.ps`, `waterd.ps`): rippled and reflecting the sky, blended over the depth behind it
 * and distorting it. The engine's own look by default: its constants are `shared/waterconfig.h`'s and `def_distort`.
 */
export type RenderWaterSettings = {
  /** Off, what lies under the water shows. */
  isEnabled: boolean;
  /** The engine's water, or the refractive water, which `refractive` shapes. */
  mode: RenderWaterMode;
  /** `r2_soft_water`: soft water fades by the depth behind it, darkens with it and lays foam in the shallows. */
  isSoft: boolean;
  /** Whether water writes the distortion it causes, moving what is seen through it. */
  isDistorted: boolean;
  /**
   * Engine water wave height in metres (`W_POSITION_SHIFT_HEIGHT`, 1/60 at the setting's step); the refractive water
   * stays flat, its waves in its maps.
   */
  waveHeight: number | null;
  /** How fast they run: `W_POSITION_SHIFT_SPEED`. */
  waveSpeed: number | null;
  /** What the two normal layers' scroll is multiplied by, one as the engine scrolls them. */
  ripple: number | null;
  /** What the sky's reflection is multiplied by, one as the engine mixes it. */
  reflection: number | null;
  /**
   * How far the distortion target moves what is behind it, a share of the screen: `def_distort`, which moves what
   * the distorting particles write as well.
   */
  distortion: number | null;
  refractive: RenderRefractiveWaterSettings;
};
