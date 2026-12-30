// Auto-generated rust bindings. Do not edit it manually.

import { RenderGpu } from "#/types/xrf-renderer-core";
import { SettingNode } from "#/types/xrf-setting-schema";

/** Returns the default look of an object picture. */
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

/** Returns the default settings shared by every viewport. */
export const RENDER_DEFAULT_SETTINGS: RenderSettings = {
  backend: null,
  frameRate: { backgroundLimit: null, isVsync: true, limit: null },
  gpu: null,
  graph: { isCulling: true, isGrouping: true, isMerging: true, isPooling: true },
  isGpuTimed: false,
  isTextureStreaming: true,
  lowLatency: "off",
  streamingPools: { geometry: null, textures: null },
  textureFiltering: "anisotropic8",
  textureQuality: "full",
  threadAffinity: "auto",
  timeSliceBudget: 0.5,
};

/** Default GPU time a frame gives to deferrable work, in milliseconds. */
export const RENDER_DEFAULT_TIME_SLICE_BUDGET: number = 0.5;

/** Returns the default features of a view, which match the engine's look. */
export const RENDER_DEFAULT_VIEW_FEATURES: RenderViewFeatures = {
  ambientOcclusion: {
    gtao: { slices: 3, steps: 3 },
    isEnabled: true,
    method: "gtao",
    plantStrength: 0.5,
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
  exposure: {
    adaptation: 1.0,
    amount: 0.7,
    compensation: 0.0,
    isEnabled: true,
    lowLuminance: 0.0001,
    middleGray: 1.0,
    skyAdaptation: 0.2,
  },
  fog: { density: 0.4, height: 8.0, mode: "distance", scattering: 0.0, skyColor: 0.75, skyFade: 0.75, sunColor: 0.1 },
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
      shadowStrength: 0.85,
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
    surfaceSmoothing: 0.1,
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
    sunRate: 30.0,
    swayCascades: 4,
    swayRates: [30.0, 30.0, 15.0, 15.0],
  },
  sunShafts: { minimum: 0.0 },
  sunTint: 0.0,
  terrain: { rotation: 0.0, scale: 2.0, sharpness: 7.0, tiling: "engine" },
  tonemap: "combine",
  volumetric: { anisotropy: 0.25, distance: 120.0, intensity: 1.0, mode: "off" },
  water: {
    distortion: 0.05,
    isDistorted: true,
    isEnabled: true,
    isSoft: true,
    mode: "skyReflection",
    reflection: 1.0,
    refractive: {
      blurNoise: 1.0,
      calmFlow: 1.0,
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

/** Returns the default output of a view: its drawing size and upscaling. */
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
 * Returns the schema of the settings that quality presets and feature tools choose, with the bounds of each.
 *
 * It joins the view's features, the output's upscaling, and the shared settings a preset sets
 * (`RenderSettings::describe_preset`). Device settings are left out.
 */
export const RENDER_FEATURE_SCHEMA: SettingNode = {
  ambientOcclusion: {
    gtao: {
      slices: {
        about: "Directions searched around each pixel; more give less noise and cost more GPU time.",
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
        about: "Depth reads each way along a direction.",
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
    isEnabled: {
      about: "Whether nearby geometry darkens the ambient light, as in creases and corners.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    method: {
      about:
        "Method that finds the occlusion. The traced method is accumulated and filtered as the visibility bitmask's settings say.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "Horizon search (GTAO), which treats every visible surface as infinitely thick.", value: "gtao" },
        {
          about:
            "Visibility bitmask (VBAO), which gives every occluder a set thickness, so light passes behind thin things.",
          value: "vbao",
        },
        {
          about:
            "Short rays traced against the level's geometry (RTAO), so geometry that is hidden or off screen occludes too. A GPU without ray tracing uses VBAO instead.",
          value: "rtao",
        },
      ],
    },
    plantStrength: {
      about:
        "Share of the occlusion that grass and leaves take: 1 for all of it, 0 for none. The search takes every blade for a solid block, so whole it blackens the inside of a tuft.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    radius: {
      about: "Radius around a point within which geometry occludes it, in metres.",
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
        about: "Rays traced from each point every frame; more give less noise and cost more GPU time.",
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
      about: "Darkness of the occlusion, as a power: 0 for none, 1 for the method's own result, 2 for its square.",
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
        about:
          "Most frames each pixel's occlusion is averaged over; 1 averages none, which leaves the noise visible but still.",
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
        about: "Share of the light bounced between the sides of a surface's creases that is added back.",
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
        about: "Directions searched around each pixel; more give less noise and cost more GPU time.",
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
        about: "Depth reads each way along a direction.",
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
        about:
          "Depth behind a visible surface that counts as solid, in metres; light passes behind anything thinner. Above two metres it no longer differs from an infinitely thick occluder.",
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
  antialiasing: {
    about: "Edge smoothing of the finished frame.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      { about: "No smoothing.", value: "none" },
      { about: "One pass over the frame's edges: the softest and cheapest method.", value: "fxaa" },
      { about: "Three passes over the frame's edges: crisp and stable.", value: "smaa" },
      {
        about: "Temporal antialiasing: each frame is jittered within the pixel and resolved with earlier frames.",
        value: "taa",
      },
      {
        about:
          "FSR 3.1, AMD's temporal upscaler, which also tracks motion, newly uncovered areas, changes of light and thin details.",
        value: "fsr",
      },
      {
        about: "DLSS, NVIDIA's learned temporal upscaler; needs an RTX GPU and falls back to FSR without one.",
        value: "dlss",
      },
    ],
  },
  bloom: {
    isEnabled: {
      about: "Whether X-Ray's bloom is drawn; the mip-chain bloom replaces it when that method is chosen.",
      isTuning: true,
      kind: "flag",
      none: null,
    },
    radius: {
      about: "Blur radius, in texels of the 256 by 256 bloom target (`r2_ls_bloom_kernel_g`).",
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
      about: "Blur strength (`r2_ls_bloom_kernel_scale`).",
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
      about:
        "Value subtracted from the brightness that scales the blur; a higher one leaves only brighter parts glowing (`r2_ls_bloom_threshold`).",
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
      about: "Strength of the colour split at the corners.",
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
      about: "Aperture as an f-number; lower opens the lens wider and keeps less in focus.",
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
      about: "Distance from the camera to the focus plane, in metres.",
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
      about: "Size of a grain, in pixels.",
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
      about: "Strength of the grain, which also varies with the brightness of the frame.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isAberrated: {
      about: "Whether the lens splits red and blue apart towards the edges of the frame.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isDefocused: {
      about: "Whether things nearer or farther than the focus distance blur by depth of field.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isGrained: {
      about: "Whether film grain is added, varying every frame.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isMotionBlurred: {
      about: "Whether moving things blur along their motion while the shutter is open.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isVignetted: {
      about: "Whether the lens darkens the corners of the frame.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    motionLimit: {
      about: "Longest motion blur, as a share of the frame's height.",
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
      about:
        "Sensor height in millimetres, which with the field of view gives the focal length; 24 is full-frame film.",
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
      about: "Share of a frame the shutter stays open: 0 is closed, 0.5 is film's 180° shutter, 1 is the whole frame.",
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
      about: "Share of the lens's natural corner falloff that is shown.",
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
  colorSpace: {
    about: "Space the light is computed in, either display-encoded values as in X-Ray or linear light.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      {
        about: "Display-encoded values, as X-Ray lights: textures, weather colours and lamps are used as stored.",
        value: "gamma",
      },
      {
        about:
          "Linear light: colours are decoded before lighting, and the frame is shown through the display transform. In development: its light ratios and tonemap are not calibrated yet.",
        value: "linear",
      },
    ],
  },
  corrections: {
    exposure: {
      about: "Multiplier of the frame's brightness.",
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
      about: "Gamma of the frame, applied as the power `1 / gamma`; higher brightens the mid tones.",
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 2.2,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    grading: {
      about: "Colour the mid tones are graded towards; black grades nothing.",
      isTuning: true,
      kind: "list",
      least: 3,
      max: 1.0,
      min: 0.0,
      most: 3,
      none: null,
    },
    saturation: {
      about: "Saturation of the frame: 0 is grey, 1 is unchanged.",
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
  debanding: {
    mode: {
      about: "Smoothing of visible colour bands in the sky and its clouds.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "The sky unchanged, as X-Ray draws it.", value: "off" },
        {
          about:
            "The sky and its clouds smoothed, by averaging each texel with neighbours less than one colour step apart.",
          value: "smoothed",
        },
      ],
    },
  },
  displayTransform: {
    about: "Transform that brings linear lighting's frame to the display.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      {
        about:
          "X-Ray's curve, which shows the authored levels as X-Ray does. Each channel clips separately, so bright colours shift to yellow and white.",
        value: "engine",
      },
      {
        about: "AgX, Blender's default view since 4.0, whose highlights roll off towards white without a hue shift.",
        value: "agx",
      },
      {
        about:
          "Khronos PBR Neutral, which keeps colours unchanged up to near white, then compresses and desaturates them. It suits materials that must look as authored.",
        value: "pbrNeutral",
      },
    ],
  },
  exposure: {
    adaptation: {
      about: "Speed at which exposure follows the frame (`r2_tonemap_adaptation`).",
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
      about: "Strength of the adaptation, from 0 for none to 1 for full (`r2_tonemap_amount`).",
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
      about: "Exposure compensation in stops, in linear light only; positive brightens, negative darkens.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 6.0,
      min: -6.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isEnabled: {
      about:
        "Whether exposure adapts to the brightness of the frame (`r2_tonemap`). When off it stays at a daylight value, which the compensation shifts in linear light.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    lowLuminance: {
      about: "Lowest luminance used, so a black frame is not brightened without limit (`r2_tonemap_lowlum`).",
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
      about: "Luminance the frame is brought towards (`r2_tonemap_middlegray`).",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    skyAdaptation: {
      about:
        "Share of the adaptation's brightening that the sky and the fog take, at the anchored light level only. At 1 they brighten as much as the land, as in X-Ray; at 0 a night's sky stays as dark as it is painted.",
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
  fog: {
    density: {
      about: "Extra thickness of the distance fog where the height fog is full; 1 doubles it.",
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
      about:
        "Distance above and below the world's zero height over which the height fog grows from none to full, in metres.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 20.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: {
      about:
        "Type of fog, either the weather's distance fog or one that is also thicker near the ground and tinted towards the sun.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "The weather's distance fog, as in X-Ray.", value: "distance" },
        {
          about:
            "Distance fog that is thicker below a height, tinted towards the sun, with bright parts of the frame blurred into it.",
          value: "height",
        },
      ],
    },
    scattering: {
      about: "Strength at which bright parts of the frame blur into the height fog; 0 for none.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    skyColor: {
      about:
        "Share of the fog's colour taken from the sky along the view, at the anchored light level only. At 0 the fog keeps the weather's colour, as in X-Ray; at 1 it takes the sky's alone.",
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
      about:
        "Fog share at which fogged surfaces start to fade into the sky, reaching it at full fog; height fog only. At 0 they fade by the square of the fog, as in X-Ray, which shows the sky through the middle distance.",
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
      about: "Strength of the sun's colour in the height fog when looking towards the sun.",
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
    mode: {
      about:
        "Rendering method of glass, either X-Ray's blended texture or physically based glass that refracts and reflects.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about:
            "X-Ray's glass: its texture blended over the scene behind, mixed towards the sky where the glass is thin.",
          value: "blended",
        },
        {
          about:
            "Physically based glass: it refracts the scene behind, blurs it where dirty, reflects the sky more at grazing angles and shows the sun's highlight.",
          value: "refractive",
        },
      ],
    },
    refraction: {
      about: "Refraction strength of refractive glass: 0 is flat, 1 is the designed bend.",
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
      about: "Contrast in linear light, as a power of luminance around middle grey; 1 leaves it unchanged.",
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
      about: "Saturation in linear light, mixed with a colour's own luminance; 0 is grey, 1 is unchanged.",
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
        about: "Strength at which grass is pushed aside (`ssfx_int_grass_params_1.y`).",
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 5.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      isCameraBending: {
        about: "Whether the camera bends the grass around it, as the player does (`ssfx_grass_interactive.x`).",
        isTuning: false,
        kind: "flag",
        none: null,
      },
      isEnabled: {
        about: "Whether the camera, creatures and shots bend the grass.",
        isTuning: false,
        kind: "flag",
        none: null,
      },
      radius: {
        about:
          "Bending radius in metres, around the camera and any bender without its own reach (`ssfx_int_grass_params_1.x`).",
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
        about: "Strength at which grass is pushed down (`ssfx_int_grass_params_1.z`).",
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
      about:
        "Spacing of the grass (`r__detail_density`); 0.2 is the densest, 0.99 the sparsest. X-Ray's console allows 0.1. Below 0.2 the widest radius needs more memory than the GPU process can hold, and the renderer crashes.",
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
        about: "Distance the wind pushes the grass downwind.",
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
        about: "Drift speed of the grass's flow field.",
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
        about: "Strength at which the flow field tosses the grass.",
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
        about: "Height gusts lift the grass by.",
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
        about: "Distance between two gusts, in metres.",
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
        about:
          "Strength of gusts that travel with the wind, calming and driving the foliage and tilting the grass; 0 for none.",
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
        about: "Lowest wind the foliage moves at, as a share of the strongest wind.",
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      mode: {
        about: "Motion of trees and grass in the wind, either X-Ray's sway or a flow field that drifts with the wind.",
        isTuning: false,
        kind: "choice",
        none: null,
        values: [
          {
            about:
              "X-Ray's motion: trees lean with a wind that turns as the weather's `trees_*` keys say, and grass waves in place.",
            value: "sway",
          },
          {
            about:
              "Trunks swing downwind, and a flow field drifting with the weather's wind carries branches and grass.",
            value: "flowField",
          },
        ],
      },
      shadowStrength: {
        about: "Share of the sunlight that swaying trees, trunks and leaves alike, block for what stands behind them.",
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
        about: "Share of the sun's colour kept by the light that shines through leaves and grass; 0 leaves it grey.",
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
        about:
          "Strength of sunlight that shines through leaves and grass from behind; only the flow-field mode draws it. The most passes all the light that a leaf's lit side leaves.",
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.5,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      treesBend: {
        about: "Distance the trunks swing.",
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
        about: "Drift speed of the branches' flow field.",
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
        about: "Swing speed of the trunks.",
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
      about: "Scale of every planted tuft (`r__detail_height`).",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.5,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isAligned: {
      about: "Whether a tuft stands along the ground's normal rather than straight up.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isEnabled: { about: "Whether the grass is drawn.", isTuning: false, kind: "flag", none: null },
    isShadowed: {
      about:
        "Whether the grass casts shadows, which it never does in X-Ray. Contact shadows work within the shadow radius. Under ray reconstruction or traced occlusion the grass's shadows from the sun and the lamps are traced. Otherwise only the sun's are drawn, into its nearest cascades (`ssfx_grass_shadows`).",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    radius: {
      about: "Radius around the camera grass is planted in, in whole metres (`r__detail_radius`).",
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
      about:
        "Number of the sun's nearest cascades the grass cards are drawn into; 0 leaves the contact shadows only. The fourth cascade starts past the greatest shadow radius, so 3 is enough.",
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
      about:
        "Distance from the camera to which grass casts shadows, in metres, fading over the last fifth. Card shadows also end where their cascades do.",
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
      about: "Share of the light a blade blocks in every grass shadow; 1 shades like a wall, less lets light through.",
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
      about:
        "Steepest slope grass is planted on, in degrees, thinning out over the last fifth; 90 plants on any ground, as X-Ray does.",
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
    about: "Strength at which the baked hemisphere darkens the ambient, 0 for none; a tuning value of the view itself.",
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
      about: "Strength of the bounced light; 1 adds all of it, and more makes up for light from off the screen.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: {
      about: "Light that surfaces bounce onto each other, either none or one bounce between the surfaces on screen.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "No bounced light, only the hemisphere and ambient light, as in X-Ray.", value: "ambient" },
        {
          about: "Sunlight and lamplight on visible surfaces, bounced once onto the surfaces facing them.",
          value: "screenSpace",
        },
      ],
    },
    radius: {
      about: "Radius light is gathered from, in metres; at least the ambient occlusion's radius.",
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
      about: "Search steps beyond the ambient occlusion's radius.",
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
  isDepthPrepassed: {
    about:
      "Whether the depth of opaque surfaces is drawn first, so the G-buffer shades each pixel once. It costs a little where few surfaces overlap, such as open ground seen from above.",
    isTuning: false,
    kind: "flag",
    none: null,
  },
  isOcclusionCulled: {
    about: "Whether surfaces hidden behind the last frame's depth are skipped.",
    isTuning: false,
    kind: "flag",
    none: null,
  },
  lightLevel: {
    about: "Brightness of linear lighting's sources relative to each other and to daylight.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      {
        about:
          "Weathers and lamps as authored: a night as bright as in X-Ray, and lamps about a thousand times as bright as real ones.",
        value: "authored",
      },
      {
        about:
          "Authored brightness converted to light that adds linearly, so open shade and full sun each match X-Ray's.",
        value: "anchored",
      },
      {
        about:
          "Real-world brightness: nights dim to a fraction of a lux, and lamps and self-lit surfaces match real ones. Exposure never shows the dark more than a few stops under middle grey.",
        value: "physical",
      },
    ],
  },
  lightScales: {
    ambient: {
      about: "Multiplier of the ambient light (`r2_sun_lumscale_amb`).",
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
      about: "Multiplier of the light from the sky's hemisphere (`r2_sun_lumscale_hemi`).",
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
      about: "Multiplier of the sun's colour (`r2_sun_lumscale`).",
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
    falloff: {
      about: "Falloff of lamps, at the anchored light level only.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about:
            "Inverse square of the distance to the bulb, brighter near it and dimmer towards the lamp's range. It gives as much light within the range as X-Ray's falloff does.",
          value: "physical",
        },
        { about: "X-Ray's `1 - d²/r²`, which lights rooms evenly.", value: "engine" },
      ],
    },
    isEnabled: {
      about: "Whether lamps and the level's other local lights are drawn.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isLevelLights: {
      about:
        "Whether the lights of the level file are drawn too, on top of the lightmaps that already hold them. X-Ray draws them only with `r2_allow_r1_lights`.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isShadowed: {
      about: "Whether the lights that cast shadows in X-Ray cast them.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isVolumetric: {
      about: "Whether shadowed lights scatter light shafts in the froxel volume (`r2_volumetric_lights`).",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    shaftStrength: {
      about: "Strength of every lamp's shafts; 1 is the game's.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    shafts: {
      about: "Choice of the shadowed lamps that scatter light shafts, either X-Ray's or every one.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "The lamps that the level gives shafts, as in X-Ray.", value: "engine" },
        { about: "Every shadowed lamp, with X-Ray's default shafts unless it has its own.", value: "shadowed" },
      ],
    },
  },
  lod: {
    geometryLod: {
      about:
        "Distance to which full detail is kept; a higher value keeps it farther by lowering every screen size threshold (`r__geometry_lod`).",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 2.0,
      min: 0.1,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isImpostors: { about: "Whether distant trees are drawn as impostors.", isTuning: false, kind: "flag", none: null },
    ssaA: {
      about: "Screen size below which a clump of trees draws its impostor (`r2_ssa_lod_a`).",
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
      about: "Screen size above which a clump of trees draws its trees (`r2_ssa_lod_b`).",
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
      about: "Screen size below which an instanced object is not drawn (`r__ssa_discard`).",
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
      about: "Screen size below which a progressive mesh is drawn at its coarsest (`r__ssa_glod_end`).",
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
      about: "Screen size above which a progressive mesh is drawn at full detail (`r__ssa_glod_start`).",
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
      about: "Spread of the blur's samples at each halving size, in texels; higher widens the glow.",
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
      about: "Exposure the bloom is tonemapped at; higher is brighter.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: {
      about: "Bloom method, either X-Ray's or a mip chain that blurs the bright parts over six halving sizes.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "X-Ray's bloom, set by the level's look (`phase_bloom`).", value: "separable" },
        {
          about:
            "Bright parts and self-lit surfaces of the finished frame, blurred over six halving sizes and back and laid over the frame.",
          value: "mipChain",
        },
      ],
    },
    sky: {
      about: "Strength of the sky's bloom relative to the rest of the frame.",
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
      about:
        "Power the finished frame is raised to before it blooms; a higher value leaves only brighter parts glowing.",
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
      about: "Saturation of the bloom: 0 is grey, 1 is unchanged.",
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
      about:
        "Strength of blending terrain layers by height, so the highest shows through; 0 blends by the terrain mask alone.",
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
      about:
        "Darkness of the hollows in the relief and of the pores its smoothing fills; 1 is the designed strength, 0 for none, 2 the most.",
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
      about: "Depth of parallax occlusion on terrain, in the detail's texture coordinates.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.2,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isRefined: {
      about: "Whether a march is refined by halving its last step three times.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isSteep: {
      about: "Whether level surfaces whose texture asks for it draw steep parallax (`r2_steep_parallax`).",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    mode: {
      about:
        "Parallax method of the level's surfaces, either X-Ray's steep parallax or parallax occlusion, which also covers terrain.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about: "X-Ray's steep parallax, on level surfaces whose texture asks for it and never on terrain.",
          value: "steep",
        },
        {
          about:
            "Parallax occlusion, on terrain too: its layers are marched over their detail heights, shadow themselves and blend by height.",
          value: "occlusion",
        },
      ],
    },
    range: {
      about: "Distance to which parallax occlusion is drawn on terrain, in metres, fading over the last fifth.",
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
      about: "Strength of the shadow the relief casts into its own hollows, from 0 for none to 1 for full.",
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
      about: "Most steps of an occlusion march, taken at grazing angles; looking straight down takes three.",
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
      about:
        "Depth of parallax occlusion on level surfaces whose texture asks for parallax, in its own texture coordinates. It is held to 20 cm where a repeat of the texture spans so far that it would reach deeper.",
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
      about: "Distance to which parallax occlusion is drawn on level surfaces, in metres.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 100.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    surfaceSmoothing: {
      about:
        "Width of the slope that ragged edges in a level surface's heights are smoothed to, as a share of the relief's depth; 0 keeps the heights as authored. The width is taken up to a whole mip level, so it changes at a doubling.",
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
  rain: {
    distance: {
      about: "Distance to which puddles are drawn, in metres, fading over the last sixth.",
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
      about:
        "Side of the square around the camera in which refractive drops fall, in metres; they thin out past 15 metres.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 150.0,
      min: 5.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    drops: {
      about:
        "Rendering method of falling rain, either X-Ray's streaks or drops that refract the scene; independent of the wetness it leaves.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "X-Ray's streaks: the rain texture tinted by the weather's rain colour.", value: "streaks" },
        {
          about:
            "Thin drops that refract a blurred copy of the scene and glint with the light around them, with splashes that refract the surface they land on. They fall slower where the camera looks.",
          value: "refractiveDrops",
        },
      ],
    },
    isReliefFlooded: {
      about:
        "Whether puddles fill the relief of parallax-occluded ground from its hollows up, with shores that follow it.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    mode: {
      about: "Wetness that rain leaves, either X-Ray's wet surfaces alone or puddles as well.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about: "X-Ray's wet surfaces only: splashes and running water near the camera, only while it rains.",
          value: "wetSurfaces",
        },
        {
          about:
            "Puddles as well, on flat, low terrain: they fill with the rain, drain after it and reflect as the reflection settings say.",
          value: "puddles",
        },
      ],
    },
    pace: {
      about: "Speed at which the level wets and dries and its puddles fill and drain, as a multiple of the game's.",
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
      about: "Share of puddle sites that hold a puddle: 0 for none, 1 for about 7 in 10, 2 for nearly all.",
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
      about: "Strength of the puddles' reflections; 0.4 reflects as water does.",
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
      about:
        "Distance to which rings of refractive drops ripple water and puddles, in metres, fading over the last fifth.",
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
      about: "Width of the rings of refractive drops and the length of their waves; 1 is the designed size.",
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
      about: "Strength of the rings of refractive drops; 1 is the designed strength.",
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
      about: "Strength of rain ripples on puddles; 1 is the designed strength.",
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
      about:
        "Longest reflection ray in metres, for the surfaces and the water; past 200 a ray leaves the frame before its end.",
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
      about: "Multiplier of the surfaces' reflections; 1 follows the material.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isDryTraced: {
      about:
        "Whether dry surfaces that reflect only a dielectric's 4% are traced. When off they reflect the prefiltered sky until rain wets them, and only metal and glass-like surfaces are traced.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isRayBudgeted: {
      about:
        "Whether dim, blurred or rough reflections trace fewer rays and fill the rest from their neighbours. It saves most at the full trace size and under ray reconstruction, where every pixel would trace.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isTraced: {
      about:
        "Whether reflection rays that miss on screen are traced against the level's static geometry. A hit is lit and replaces the sky, on the surfaces and the water while each reflects. A GPU without ray tracing reflects the sky.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isWaterFullyTraced: {
      about:
        "Whether the water traces every pixel every frame while missed rays are traced, so it reflects things the screen cannot show, such as the underside of a pipe. It costs one ray for each water pixel, and includes the grass near the camera. When off, the screen is used first and only its misses are traced, at the trace interval.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isWaterReflected: {
      about: "Whether refractive water reflects the screen; when off it reflects the sky cube only.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    mode: {
      about:
        "Reflections of the ground, puddles and other glossy surfaces, either X-Ray's sky cube or a trace over the screen.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about:
            "X-Ray's reflections, read from the sky's cube along the reflected direction and weighted by the surface's gloss.",
          value: "cubeMap",
        },
        {
          about:
            "Reflections of what is on screen, found by a ray over the frame's depth. A ray that hits nothing falls back to the reflection probe.",
          value: "screenSpace",
        },
      ],
    },
    probe: {
      about: "Resolution of the reflection probe, read by rays that hit nothing on screen.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "256 texels a side and 12 MB, for soft reflections.", value: "r256" },
        {
          about: "512 texels a side and 50 MB, about a seventh of the frame's detail at the default field of view.",
          value: "r512",
        },
        { about: "1,024 texels a side and 200 MB, the cost of a planar reflection.", value: "r1024" },
      ],
    },
    reach: {
      about:
        "Distance to which rain makes the ground glossy enough to reflect, in metres, fading over the last fifth; X-Ray wets 25 metres.",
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
      about: "Brightness of the sky's highlights in traced reflections; 1 matches the sky as X-Ray shows it.",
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
      about: "Most cells of the depth pyramid a surface's ray crosses; a rough surface's ray crosses half as many.",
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
      about:
        "Frames between traced rays of a pixel that misses on screen; the last result is kept in between. A higher interval costs less but refreshes reflections later.",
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
      about:
        "Highest roughness that is traced, fading over the last third into the prefiltered sky that rougher surfaces reflect.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 1.0,
      min: 0.2,
      none: null,
      recommended: [0.4, 0.7],
      wastedAbove: null,
    },
    traceSize: {
      about: "Resolution the surfaces' rays are traced at.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "Half the frame's width and height, one ray for four pixels.", value: "half" },
        { about: "The frame's full width and height.", value: "full" },
      ],
    },
    waterSteps: {
      about: "Steps of the water's march over the screen.",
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
      about:
        "Offset of a point along its normal before it is compared, in texels of its cascade; it prevents self-shadowing.",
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
      about: "Width of the band at a cascade's edge that blends into the next one, as a share of the cascade's width.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.4,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    cascades: {
      about: "Width of each cascade in metres, nearest first; one to four cascades.",
      isTuning: false,
      kind: "list",
      least: 1,
      max: 2000.0,
      min: 1.0,
      most: 4,
      none: null,
    },
    contact: {
      intensity: {
        about: "Share of the light a hit blocks; 1 blocks all of it.",
        isInteger: false,
        isTuning: false,
        kind: "number",
        max: 1.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      isFullResolution: {
        about:
          "Whether the sun's rays are marched at the frame's full size rather than half. At half size thin blades of grass flicker under temporal antialiasing. A frame upscaled from half its size or less is always marched at full size.",
        isTuning: false,
        kind: "flag",
        none: null,
      },
      length: {
        about: "Length of each pixel's ray in metres, which never passes a local light.",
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
        about:
          "Most shadowed local lights each pixel marches towards, strongest first; 0 leaves the sun's contact shadows only.",
        isInteger: true,
        isTuning: false,
        kind: "number",
        max: 8.0,
        min: 0.0,
        none: null,
        recommended: null,
        wastedAbove: null,
      },
      mode: {
        about: "Small shadows added to the shadow maps, either none or ones found in the frame's depth.",
        isTuning: false,
        kind: "choice",
        none: null,
        values: [
          { about: "Shadow maps only, as in X-Ray.", value: "cascadesOnly" },
          {
            about:
              "Contact shadows on top of the shadow maps: each pixel marches a ray towards the light over the frame's depth.",
            value: "screenSpace",
          },
        ],
      },
      steps: {
        about: "Depth reads along each ray.",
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
        about:
          "Depth behind a visible surface that counts as solid, in metres near the camera; it grows with distance.",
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
      about: "Reach of the shadow filter in texels each way: 0 compares the four around the point, 1 a 3 by 3 square.",
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 3.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isEnabled: {
      about: "Whether the sun casts shadows, which its light shafts and contact shadows need.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isStaggered: {
      about:
        "Whether the farther cascades are redrawn on fewer frames, at most every 2nd, 4th and 8th for the second to the fourth. Their swaying trees are then also redrawn in larger parts on frames of their own, and the grass's shadows skip the frames that still leave them redrawn 60 times a second.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    resolution: {
      about: "Width and height of each cascade's map, in texels.",
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 8192.0,
      min: 256.0,
      none: null,
      recommended: [1024.0, 4096.0],
      wastedAbove: null,
    },
    sunRate: {
      about:
        "Most redraws of a cascade a second for the turning sun alone. The sun redraws a cascade once its longest shadow has moved half a texel, which under a low sun is many times a second. A lower rate costs less then, but shadows creep in larger steps.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 120.0,
      min: 10.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    swayCascades: {
      about: "Number of nearest cascades whose trees keep swaying; the farther ones keep the trees as last drawn.",
      isInteger: true,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    swayRates: {
      about:
        "Most redraws of each cascade's swaying trees a second, nearest first; the last value also covers any cascade after it. A lower rate costs less, but the trees' shadows move in visible steps. Each redraw is spread over the frames of its interval.",
      isTuning: false,
      kind: "list",
      least: 1,
      max: 60.0,
      min: 15.0,
      most: 4,
      none: null,
    },
  },
  sunShafts: {
    minimum: {
      about: "Lowest density of the shafts, whatever the weather sets; 0 keeps the weather's (`r2_sunshafts_min`).",
      isInteger: false,
      isTuning: true,
      kind: "number",
      max: 0.5,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
  },
  sunTint: {
    about:
      "Share of the weather's sun colour in the sun's hue at the physical light level: 0 uses the atmosphere's alone, 1 the weather's.",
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
      about:
        "Largest turn of each copy, where 1 is up to half a turn either way. Details have light and shade painted in, which turns with them, so even 0.2 can mottle the ground with hexagons lit from different sides.",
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
      about:
        "Density of the hexagon grid; higher makes smaller hexagons. At 2 the hexagon corners are about a seventh of a detail's repeat apart, small enough to scatter fine repeated features instead of moving whole rows of them.",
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
      about:
        "Sharpness of the seams between copies; lower blends them wider and blurrier, higher keeps each copy whole. The hex tiling demo uses 7.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 32.0,
      min: 1.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    tiling: {
      about: "Tiling method of the detail textures; the other fields shape hex tiling only.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "Plain repeat every few metres, as in X-Ray.", value: "engine" },
        {
          about:
            "Hex tiling, which hides the repeat: each texture is read in three randomly offset and turned copies, blended over a grid of hexagons.",
          value: "hexTiling",
        },
      ],
    },
  },
  textureFiltering: {
    about: "Texture filtering of the level's surfaces in every viewport; object pictures have their own.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      { about: "Trilinear filtering, which blurs surfaces seen at grazing angles.", value: "trilinear" },
      { about: "Anisotropic filtering with up to 2 samples.", value: "anisotropic2" },
      { about: "Anisotropic filtering with up to 4 samples.", value: "anisotropic4" },
      { about: "Anisotropic filtering with up to 8 samples.", value: "anisotropic8" },
      { about: "Anisotropic filtering with up to 16 samples, the sharpest.", value: "anisotropic16" },
    ],
  },
  textureQuality: {
    about:
      "Largest size the textures are loaded at, in place of X-Ray's `texture_lod`; object pictures have their own. A texture covering a whole level, such as a lightmap, or packing many pictures, such as sprites, is kept whole.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      { about: "At most 512 texels a side.", value: "low" },
      { about: "At most 1024 texels a side.", value: "medium" },
      { about: "At most 2048 texels a side.", value: "high" },
      { about: "Textures as they are stored.", value: "full" },
    ],
  },
  tonemap: {
    about: "Point of the frame at which it is tonemapped.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      {
        about:
          "X-Ray's order: the lit scene is tonemapped once it is combined, and later passes draw colours that are already tonemapped.",
        value: "combine",
      },
      {
        about:
          "Late tonemapping: the scene stays linear light through every pass, as upscalers expect, and is tonemapped once at the viewport's size.",
        value: "output",
      },
    ],
  },
  upscaling: {
    dlssPreset: {
      about: "DLSS super resolution model.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about:
            "NVIDIA's choice, which a driver update may change: K for DLAA, Quality and Balanced, M for Performance, L for Ultra Performance.",
          value: "default",
        },
        { about: "Transformer model like K, with slightly less ghosting and more flicker.", value: "j" },
        { about: "Transformer model with the best image and the highest cost.", value: "k" },
        { about: "NVIDIA's model for Ultra Performance.", value: "l" },
        { about: "NVIDIA's model for Performance.", value: "m" },
      ],
    },
    isRayReconstructed: {
      about:
        "Whether DLSS ray reconstruction replaces super resolution, denoising and upscaling the frame in one network. It needs a GPU that supports it and a scene in linear light, from linear lighting or the late tonemap.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    rayReconstructionPreset: {
      about: "DLSS ray reconstruction model.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "NVIDIA's choice, which a driver update may change, but model E in linear light.", value: "default" },
        { about: "Transformer model of DLSS 4, the one games ship.", value: "d" },
        { about: "Another model of DLSS 4, not described in NVIDIA's guides.", value: "e" },
        { about: "Second-generation transformer model of DLSS 4.5, NVIDIA's current choice.", value: "f" },
      ],
    },
    scale: {
      about:
        "Size the scene is drawn at before it is upscaled, from the viewport's own down to a third of each side. TAA, FSR and DLSS upscale over several frames; the other antialiasing modes use FSR 1.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "The viewport's own size.", value: "native" },
        { about: "About three quarters of each side, a ratio of 1.3.", value: "ultraQuality" },
        { about: "Two thirds of each side, a ratio of 1.5.", value: "quality" },
        { about: "About 59% of each side, a ratio of 1.7.", value: "balanced" },
        { about: "Half of each side, a ratio of 2.", value: "performance" },
        { about: "A third of each side, a ratio of 3.", value: "ultraPerformance" },
      ],
    },
    sharpening: {
      about: "RCAS sharpening of an upscaled or temporally resolved frame, from 0 for none to 1 for the most.",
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
      about: "Preference for scattering forwards: 0 scatters evenly in all directions, 0.9 almost only ahead.",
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
      about: "Depth of the froxel volume along the view, in metres.",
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
      about: "Scattering strength of the froxel volume; 1 is the designed strength.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 4.0,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    mode: {
      about: "Light scattered by the air, either none or a volume that the sun and the lamps with shafts scatter in.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        { about: "No light scattered by the air.", value: "off" },
        {
          about:
            "A grid along the view (froxels) in which the sun and the lamps with shafts scatter, shadowed and accumulated over frames.",
          value: "froxels",
        },
      ],
    },
  },
  water: {
    distortion: {
      about:
        "Largest shift of what is seen through distorting water and particles, as a share of the screen (`def_distort`).",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 0.2,
      min: 0.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    isDistorted: {
      about: "Whether water distorts what is seen through it.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isEnabled: {
      about: "Whether water is drawn; when off, what lies under it shows.",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    isSoft: {
      about:
        "Whether the water fades and darkens with the depth behind it and lays foam in the shallows (`r2_soft_water`).",
      isTuning: false,
      kind: "flag",
      none: null,
    },
    mode: {
      about:
        "Rendering method of water, either X-Ray's, which reflects the sky, or refractive water, which has settings of its own.",
      isTuning: false,
      kind: "choice",
      none: null,
      values: [
        {
          about: "X-Ray's water, which reflects the sky over its base texture (`water.ps`, `waterd.ps`).",
          value: "skyReflection",
        },
        {
          about: "Water that refracts what lies under it, clouds with depth, reflects the scene and has soft edges.",
          value: "refractive",
        },
      ],
    },
    reflection: {
      about: "Strength of the sky's reflection; 1 is X-Ray's.",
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
        about: "Share of noise that mixes the clear reflection into the blurred one.",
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
        about: "Speed the water keeps without wind; 1 is the designed speed, 0 stops it in still air.",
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
        about: "Brightness of the caustics on the bottom.",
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
        about: "Speed of every scrolling texture; 1 is the designed speed, 0 stops the water.",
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
        about: "Height of the waves in the parallax; 0 draws the water flat.",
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
        about: "Blur of the reflection.",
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
        about: "Strength of the reflection, on top of Fresnel; 0 for none.",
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
        about: "Distance the waves shift the scene under the water.",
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
        about: "Strength of rain ripples; 0 for none.",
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
        about: "Depth over which the water's edge fades into the ground, in metres.",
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
        about: "Brightness of the sun's highlight.",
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
        about: "Murkiness; higher clouds the water into its own colour at a smaller depth.",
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
        about:
          "Strength of the measures that hide the textures' repeat; 0 leaves it visible. They tile the second layer differently, fade in a broad layer with distance, and bend and mix the colour reads.",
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
        about: "Saturation of the reflection: 0 is grey, 1 is unchanged.",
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
      about: "Scroll speed of the two normal layers; 1 is X-Ray's.",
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
      about:
        "Wave height of X-Ray's water, in metres (`W_POSITION_SHIFT_HEIGHT`). Refractive water has a flat surface and waves in its textures only.",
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
      about: "Speed of the waves of X-Ray's water (`W_POSITION_SHIFT_SPEED`).",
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

/** Every helper icon in atlas order, row by row and left to right. */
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

/** Largest width or height of a level map, in map pixels. */
export const RENDER_MAP_MOST_PIXELS: number = 16384;

/** Highest supersampling factor of a level map tile, on each side. */
export const RENDER_MAP_MOST_SUPERSAMPLING: number = 4;

/** Largest width or height of a level map tile, in map pixels. */
export const RENDER_MAP_TILE: number = 2048;

/** Map pixels a level map tile is drawn past each side, the reach of the screen-space passes around a pixel. */
export const RENDER_MAP_TILE_MARGIN: number = 64;

/** Highest number of frames VBAO accumulates over. */
export const RENDER_MAX_AMBIENT_OCCLUSION_ACCUMULATION: number = 32;

/** Most local lights a pixel marches contact shadows towards; the size of an array in the lights' shader. */
export const RENDER_MAX_CONTACT_SHADOW_LIGHTS: number = 8;

/** Most cascades of the sun's shadow; the shader keeps their texel sizes in one `vec4`. */
export const RENDER_MAX_SHADOW_CASCADES: number = 4;

/** Largest reach of the sun's shadow filter in texels each way, the widest there is a pipeline for. */
export const RENDER_MAX_SHADOW_FILTER: number = 3;

/** Default number of frames an object's shading accumulates before its picture is kept. */
export const RENDER_OBJECT_DEFAULT_SETTLE_FRAMES: number = 8;

/** Default supersampling factor of an object picture; higher factors do not visibly improve edges. */
export const RENDER_OBJECT_DEFAULT_SUPERSAMPLING: number = 4;

/** Default texture filtering of an object picture, the sharpest one, as the picture is drawn once. */
export const RENDER_OBJECT_DEFAULT_TEXTURE_FILTERING = "anisotropic16" as const;

/** Returns the schema of an object picture's look, with the bounds of each setting. */
export const RENDER_OBJECT_LOOK_SCHEMA: SettingNode = {
  ambientColor: {
    about: "Colour of the ambient light, as red, green and blue.",
    isTuning: false,
    kind: "list",
    least: 3,
    max: 1.0,
    min: 0.0,
    most: 3,
    none: null,
  },
  ambientIntensity: {
    about: "Brightness of the uniform ambient light; 0 for none.",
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
    about: "Strength of light bounced between the object's own surfaces; 0 for none.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 4.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  colorSpace: {
    about: "Space the light is computed in: linear light, or the engine's display values.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      {
        about: "Display-encoded values, as X-Ray lights: textures, weather colours and lamps are used as stored.",
        value: "gamma",
      },
      {
        about:
          "Linear light: colours are decoded before lighting, and the frame is shown through the display transform. In development: its light ratios and tonemap are not calibrated yet.",
        value: "linear",
      },
    ],
  },
  contrast: {
    about: "Contrast of linear light before the display transform; 1 leaves it unchanged.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 2.0,
    min: 0.5,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  displayTransform: {
    about: "Transform that brings linear light to the display.",
    isTuning: false,
    kind: "choice",
    none: null,
    values: [
      {
        about:
          "X-Ray's curve, which shows the authored levels as X-Ray does. Each channel clips separately, so bright colours shift to yellow and white.",
        value: "engine",
      },
      {
        about: "AgX, Blender's default view since 4.0, whose highlights roll off towards white without a hue shift.",
        value: "agx",
      },
      {
        about:
          "Khronos PBR Neutral, which keeps colours unchanged up to near white, then compresses and desaturates them. It suits materials that must look as authored.",
        value: "pbrNeutral",
      },
    ],
  },
  fill: {
    angle: {
      about: "Direction of the light around the picture in degrees counter-clockwise: 0 is right, 90 is top.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 180.0,
      min: -180.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    color: {
      about: "Colour of the light, as red, green and blue.",
      isTuning: false,
      kind: "list",
      least: 3,
      max: 1.0,
      min: 0.0,
      most: 3,
      none: null,
    },
    elevation: {
      about:
        "Elevation from the picture's plane in degrees: 90 lights from the viewer, negative values from behind the object.",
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
      about: "Brightness of the light; 0 switches it off.",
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
    about:
      "Multiplier of additive glow, which covers nothing; 1 keeps the brightness it adds over black. A higher value keeps a glow visible over a light background.",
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
      about: "Direction of the light around the picture in degrees counter-clockwise: 0 is right, 90 is top.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 180.0,
      min: -180.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    color: {
      about: "Colour of the light, as red, green and blue.",
      isTuning: false,
      kind: "list",
      least: 3,
      max: 1.0,
      min: 0.0,
      most: 3,
      none: null,
    },
    elevation: {
      about:
        "Elevation from the picture's plane in degrees: 90 lights from the viewer, negative values from behind the object.",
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
      about: "Brightness of the light; 0 switches it off.",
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
    about: "Radius around a point within which geometry darkens it, in metres.",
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
    about: "Strength of that darkening; 0 for none.",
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
    about: "Strength of reflections of studio light panels around the viewer; 1 is natural, 0 for none.",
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
      about: "Direction of the light around the picture in degrees counter-clockwise: 0 is right, 90 is top.",
      isInteger: false,
      isTuning: false,
      kind: "number",
      max: 180.0,
      min: -180.0,
      none: null,
      recommended: null,
      wastedAbove: null,
    },
    color: {
      about: "Colour of the light, as red, green and blue.",
      isTuning: false,
      kind: "list",
      least: 3,
      max: 1.0,
      min: 0.0,
      most: 3,
      none: null,
    },
    elevation: {
      about:
        "Elevation from the picture's plane in degrees: 90 lights from the viewer, negative values from behind the object.",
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
      about: "Brightness of the light; 0 switches it off.",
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
    about: "Saturation of linear light before the display transform; 0 is grey, 1 is unchanged.",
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
    about: "Sharpening applied after the picture is reduced to its pixels; 0 for none. The live view does not show it.",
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

/** Speed of the strongest wind in metres a second, at which every wind effect reaches its maximum. */
export const RENDER_STRONGEST_WIND: number = 20.0;

/** Search density of GTAO: `slices` directions around a pixel, with `steps` depth reads each way along each. */
export type RenderAmbientOcclusionGtaoSettings = {
  /** Directions searched around each pixel; more give less noise and cost more GPU time. */
  slices: number;
  /** Depth reads each way along a direction. */
  steps: number;
};

/**
 * Search method of the ambient occlusion.
 *
 * `Gtao` follows XeGTAO.
 */
export enum ERenderAmbientOcclusionMethod {
  /** Horizon search (GTAO), which treats every visible surface as infinitely thick. */
  GTAO = "gtao",
  /** Visibility bitmask (VBAO), which gives every occluder a set thickness, so light passes behind thin things. */
  VBAO = "vbao",
  /**
   * Short rays traced against the level's geometry (RTAO), so geometry that is hidden or off screen occludes too. A
   * GPU without ray tracing uses VBAO instead.
   */
  RTAO = "rtao",
}

/** Every `ERenderAmbientOcclusionMethod` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderAmbientOcclusionMethod = `${ERenderAmbientOcclusionMethod}`;

/** Rays RTAO casts from each point every frame. */
export type RenderAmbientOcclusionRtaoSettings = {
  /** Rays traced from each point every frame; more give less noise and cost more GPU time. */
  rays: number;
};

/**
 * Ambient occlusion searched in the frame's depth at half resolution, like the engine's SSAO.
 *
 * It darkens the hemisphere and ambient light on top of the baked hemisphere occlusion. `radius` and the strengths
 * apply to every method.
 */
export type RenderAmbientOcclusionSettings = {
  /** Whether nearby geometry darkens the ambient light, as in creases and corners. */
  isEnabled: boolean;
  /**
   * Method that finds the occlusion. The traced method is accumulated and filtered as the visibility bitmask's
   * settings say.
   */
  method: RenderAmbientOcclusionMethod;
  /** Radius around a point within which geometry occludes it, in metres. */
  radius: number | null;
  /** Darkness of the occlusion, as a power: 0 for none, 1 for the method's own result, 2 for its square. */
  strength: number | null;
  /**
   * Share of the occlusion that grass and leaves take: 1 for all of it, 0 for none. The search takes every blade for a
   * solid block, so whole it blackens the inside of a tuft.
   */
  plantStrength: number | null;
  gtao: RenderAmbientOcclusionGtaoSettings;
  vbao: RenderAmbientOcclusionVbaoSettings;
  rtao: RenderAmbientOcclusionRtaoSettings;
};

/** Settings of VBAO: `slices` directions around a pixel with `steps` depth reads along each, and the fields below. */
export type RenderAmbientOcclusionVbaoSettings = {
  /** Directions searched around each pixel; more give less noise and cost more GPU time. */
  slices: number;
  /** Depth reads each way along a direction. */
  steps: number;
  /**
   * Depth behind a visible surface that counts as solid, in metres; light passes behind anything thinner.
   *
   * Above two metres it no longer differs from an infinitely thick occluder.
   */
  thickness: number | null;
  /** Share of the light bounced between the sides of a surface's creases that is added back. */
  bounce: number | null;
  /** Most frames each pixel's occlusion is averaged over; 1 averages none, which leaves the noise visible but still. */
  accumulation: number;
};

/** Edge smoothing of a viewport's finished frame. */
export enum ERenderAntialiasing {
  /** No smoothing. */
  NONE = "none",
  /** One pass over the frame's edges: the softest and cheapest method. */
  FXAA = "fxaa",
  /** Three passes over the frame's edges: crisp and stable. */
  SMAA = "smaa",
  /** Temporal antialiasing: each frame is jittered within the pixel and resolved with earlier frames. */
  TAA = "taa",
  /**
   * FSR 3.1, AMD's temporal upscaler, which also tracks motion, newly uncovered areas, changes of light and thin
   * details.
   */
  FSR = "fsr",
  /** DLSS, NVIDIA's learned temporal upscaler; needs an RTX GPU and falls back to FSR without one. */
  DLSS = "dlss",
}

/** Every `ERenderAntialiasing` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderAntialiasing = `${ERenderAntialiasing}`;

/** Distance fog in use. */
export type RenderAppliedFog = {
  color: [number | null, number | null, number | null];
  /** Distance at which the fog is total, or the far plane when that is nearer, in metres. */
  distance: number | null;
  /** Density of the fog; a higher value starts it nearer to the camera, as a share of its distance. */
  density: number | null;
};

/** Grass as planted. */
export type RenderAppliedGrass = {
  /** Planting radius around the camera in metres, in whole slots. */
  radius: number | null;
  /** Spacing of the grass, held to the engine's bounds; lower is denser. */
  density: number | null;
  height: number | null;
  /** Most tufts that the buffers hold. */
  tufts: number;
  /** Tufts that the radius and density ask for; more than `tufts` when a GPU buffer cannot hold them all. */
  wanted: number;
};

/** Height fog in use. */
export type RenderAppliedHeightFog = {
  /** Distance above and below the world's zero height over which the fog grows from none to full, in metres. */
  height: number | null;
  /** Extra thickness of the distance fog where the height fog is full; 1 doubles it. */
  density: number | null;
  /** Strength of the sun's colour when looking towards the sun. */
  sunColor: number | null;
  /** Strength at which bright parts of the frame blur into the fog, 0 while nothing is scattered. */
  scattering: number | null;
  /** Share of the height fog drawn at the camera's position: 0 indoors, 1 outdoors. */
  indoorShare: number | null;
};

/** Screen-space indirect light in use. */
export type RenderAppliedIndirectLight = {
  /** Strength of the bounced light. */
  intensity: number | null;
  /** Whether it shares VBAO's search rather than running its own. */
  isShared: boolean;
};

/** Current light of the weather, with its keyframes blended, as the passes bind it. */
export type RenderAppliedLighting = {
  /** Direction sunlight travels, in renderer space. */
  sunDirection: [number | null, number | null, number | null];
  /** Colour of the sun, times its light scale. */
  sunColor: [number | null, number | null, number | null];
  /** Ambient light as combine binds it: doubled, held above a minimum, times its light scale. */
  ambient: [number | null, number | null, number | null];
  /** Hemisphere light as combine binds it. */
  hemisphere: [number | null, number | null, number | null];
  /** Distance fog, or `None`. */
  fog: RenderAppliedFog | null;
  /** `rain_density`, 0 in dry weather. */
  rainDensity: number | null;
  /** `trees_amplitude`, 0 when trees stand still. */
  treeSway: number | null;
  /** `water_intensity`. */
  waterIntensity: number | null;
};

/** Screen-space reflections in use. */
export type RenderAppliedReflections = {
  /** Multiplier of the surfaces' reflections and of the puddles' coat. */
  intensity: number | null;
  /** Resolution the rays are traced at; `steps` is the most cells of the depth pyramid a ray crosses. */
  traceSize: RenderTraceSize;
  steps: number;
};

/** Settings a viewport's frames are drawn with, after the renderer resolved the requested ones; sent on every change. */
export type RenderAppliedReport = {
  /** Antialiasing of the finished frame, `None` while a debug target is shown. */
  antialiasing: RenderAntialiasing;
  /** Whether DLSS ray reconstruction is in use. */
  isRayReconstructed: boolean;
  /** Drawing size of the scene relative to the viewport; always native without a level. */
  renderScale: RenderScale;
  /** Shadow of the sun, or `None` when no cascade is drawn. */
  shadows: RenderAppliedShadows | null;
  /** Ambient occlusion, or `None` when it is off or the scene is unlit. */
  ambientOcclusion: RenderAmbientOcclusionSettings | null;
  /**
   * Method of the ambient occlusion, or `None` when it is not drawn; VBAO when RTAO is requested on a GPU without ray
   * tracing.
   */
  ambientOcclusionMethod: RenderAmbientOcclusionMethod | null;
  /** Screen-space indirect light, or `None` when it is not gathered. */
  indirectLight: RenderAppliedIndirectLight | null;
  /** Screen-space reflections, or `None` when they are not traced. */
  reflections: RenderAppliedReflections | null;
  /** Height fog, or `None` when it is not drawn. */
  heightFog: RenderAppliedHeightFog | null;
  /** Whether the sky is debanded. */
  isSkyDebanded: boolean;
  /** Bloom method, or `None` when no bloom is drawn. */
  bloom: RenderBloomMode | null;
  /** Local lights, or `None` when they are off. */
  lights: RenderLightsSettings | null;
  /** Grass, or `None` when none is planted. */
  grass: RenderAppliedGrass | null;
  /** Whether water is drawn. */
  isWater: boolean;
  /** Current light of the weather, or `None` for an asset viewer's own light. */
  lighting: RenderAppliedLighting | null;
  /** `suns.ltx` section of the sun or moon sprite in the sky, or `None` when the sky shows neither. */
  sun: string | null;
};

/** Shadow of the sun in use. */
export type RenderAppliedShadows = {
  /** Width of each drawn cascade in metres, nearest first. */
  cascades: Array<number | null>;
  /** Width and height of each cascade's map in texels, held to what the device allows. */
  resolution: number;
  /** Reach of the filter, in texels each way. */
  filter: number;
};

/** Lighting of an asset viewer, used in place of a level's weather: one directional light and a uniform ambient. */
export type RenderAssetLighting = {
  /** Elevation of the light above the horizon in degrees; 90 is directly overhead. */
  sunElevation: number | null;
  /** Direction of the light around the vertical in degrees; 0 looks along renderer `+z`. */
  sunAzimuth: number | null;
  sunIntensity: number | null;
  /** Colour of the light, each channel from 0 to 1. */
  sunColor: [number | null, number | null, number | null];
  ambientIntensity: number | null;
  ambientColor: [number | null, number | null, number | null];
};

/** Staging of an asset viewer: its light, its backdrop, and the texturing of its surfaces. */
export type RenderAssetPreview = {
  /** Light used in place of the weather's, or `None` for a level. */
  lighting: RenderAssetLighting | null;
  /**
   * Backdrop colour where nothing is drawn and neither sky nor fog shows, each channel from 0 to 1.
   *
   * `None` uses the level viewer's own.
   */
  backdrop: [number | null, number | null, number | null] | null;
  /** Checkerboard of the backdrop and a second colour, or `None` for a plain backdrop. */
  backdropCheckerboard: RenderBackdropCheckerboard | null;
  /** Repeats of a UV checker over a surface's base coordinate, drawn in place of its textures; 0 for none. */
  checker: number | null;
  /** Colour of surfaces that name no base texture, each channel from 0 to 1, or `None` for white. */
  plainColor: [number | null, number | null, number | null] | null;
  /**
   * Live preview of the scene's one object as its capture draws it, or `None` for the viewport's own view.
   *
   * The capture's viewer, lights and look replace the camera and every option except the backdrop, and the whole
   * sphere stays in view.
   */
  object: RenderObjectCapture | null;
};

/** Checkerboard shown where nothing is drawn, in squares of the backdrop colour and a second colour. */
export type RenderBackdropCheckerboard = {
  /** Second colour, each channel from 0 to 1. */
  color: [number | null, number | null, number | null];
  /** Side of a square, in device pixels of the viewport. */
  size: number | null;
};

/**
 * Graphics API the renderer draws with.
 *
 * It lists the backends of every platform, so settings and reports read the same everywhere; [`Self::ALL`] holds those
 * of this platform. The default is the first of them.
 *
 * Metal is experimental, as no CI job builds or tests it.
 */
export enum ERenderBackend {
  /** Direct3D 12, on Windows only. */
  D3D12 = "d3d12",
  /** Vulkan, on every system but Apple's. */
  VULKAN = "vulkan",
  /** Metal, on Apple's systems only; experimental. */
  METAL = "metal",
}

/** Every `ERenderBackend` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderBackend = `${ERenderBackend}`;

/** Report on whether the renderer can draw with a backend on this machine. */
export type RenderBackendAvailability = {
  backend: RenderBackend;
  /**
   * Hardware GPUs of the backend that have the features the renderer needs, the automatic choice first.
   *
   * Empty when the backend cannot draw.
   */
  gpus: Array<RenderGpuDescription>;
  /** Reason the backend cannot draw, or `None` when it can. */
  reason: string | null;
  /** Whether `XRF_RENDER_BACKEND` names this backend, which overrides the settings' choice. */
  isForced: boolean;
};

/** Bloom drawn over the bright parts of the frame. */
export enum ERenderBloomMode {
  /** X-Ray's bloom, set by the level's look (`phase_bloom`). */
  SEPARABLE = "separable",
  /**
   * Bright parts and self-lit surfaces of the finished frame, blurred over six halving sizes and back and laid over
   * the frame.
   */
  MIP_CHAIN = "mipChain",
}

/** Every `ERenderBloomMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderBloomMode = `${ERenderBloomMode}`;

/**
 * Console settings of the engine's bloom (`phase_bloom`), within the ranges `xrRender_console.cpp` registers.
 *
 * The least `strength` is the extended engine's; the vanilla engine's is 0.5.
 */
export type RenderBloomSettings = {
  /** Whether X-Ray's bloom is drawn; the mip-chain bloom replaces it when that method is chosen. */
  isEnabled: boolean;
  /**
   * Value subtracted from the brightness that scales the blur; a higher one leaves only brighter parts glowing
   * (`r2_ls_bloom_threshold`).
   */
  threshold: number | null;
  /** Blur radius, in texels of the 256 by 256 bloom target (`r2_ls_bloom_kernel_g`). */
  radius: number | null;
  /** Blur strength (`r2_ls_bloom_kernel_scale`). */
  strength: number | null;
};

/**
 * Physical camera effects applied after the resolve: motion blur, depth of field, vignette, chromatic aberration and
 * film grain.
 *
 * Every effect is off by default; the other fields shape each one.
 */
export type RenderCameraSettings = {
  /** Whether moving things blur along their motion while the shutter is open. */
  isMotionBlurred: boolean;
  /** Share of a frame the shutter stays open: 0 is closed, 0.5 is film's 180° shutter, 1 is the whole frame. */
  shutter: number | null;
  /** Longest motion blur, as a share of the frame's height. */
  motionLimit: number | null;
  /** Whether things nearer or farther than the focus distance blur by depth of field. */
  isDefocused: boolean;
  /** Aperture as an f-number; lower opens the lens wider and keeps less in focus. */
  fStop: number | null;
  /** Distance from the camera to the focus plane, in metres. */
  focusDistance: number | null;
  /** Sensor height in millimetres, which with the field of view gives the focal length; 24 is full-frame film. */
  sensorHeight: number | null;
  /** Whether the lens darkens the corners of the frame. */
  isVignetted: boolean;
  /** Share of the lens's natural corner falloff that is shown. */
  vignetteStrength: number | null;
  /** Whether film grain is added, varying every frame. */
  isGrained: boolean;
  /** Strength of the grain, which also varies with the brightness of the frame. */
  grainStrength: number | null;
  /** Size of a grain, in pixels. */
  grainSize: number | null;
  /** Whether the lens splits red and blue apart towards the edges of the frame. */
  isAberrated: boolean;
  /** Strength of the colour split at the corners. */
  aberrationStrength: number | null;
};

/** Opaque sRGB colour with 8 bits a channel, as in CSS. */
export type RenderColor = {
  r: number;
  g: number;
  b: number;
};

/**
 * Space a view computes its light in.
 *
 * Under `Linear`, textures and irradiance cubes are decoded by a 2.2 power. Weather and lamp colours are decoded in
 * hue only, so they keep the strength the game balanced them at.
 */
export enum ERenderColorSpace {
  /** Display-encoded values, as X-Ray lights: textures, weather colours and lamps are used as stored. */
  GAMMA = "gamma",
  /**
   * Linear light: colours are decoded before lighting, and the frame is shown through the display transform. In
   * development: its light ratios and tonemap are not calibrated yet.
   */
  LINEAR = "linear",
}

/** Every `ERenderColorSpace` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderColorSpace = `${ERenderColorSpace}`;

/** Whether small shadows are added from the frame's depth. */
export enum ERenderContactShadowMode {
  /** Shadow maps only, as in X-Ray. */
  CASCADES_ONLY = "cascadesOnly",
  /** Contact shadows on top of the shadow maps: each pixel marches a ray towards the light over the frame's depth. */
  SCREEN_SPACE = "screenSpace",
}

/** Every `ERenderContactShadowMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderContactShadowMode = `${ERenderContactShadowMode}`;

/**
 * Contact shadows, found in the frame's depth.
 *
 * They add the small shadows that the sun's cascades and the lights' maps are too coarse for. A light that casts no
 * shadow gets none, and a ray longer than a few metres finds nothing useful on screen.
 */
export type RenderContactShadowSettings = {
  /** Small shadows added to the shadow maps, either none or ones found in the frame's depth. */
  mode: RenderContactShadowMode;
  /** Length of each pixel's ray in metres, which never passes a local light. */
  length: number | null;
  /** Share of the light a hit blocks; 1 blocks all of it. */
  intensity: number | null;
  /** Depth behind a visible surface that counts as solid, in metres near the camera; it grows with distance. */
  thickness: number | null;
  /** Depth reads along each ray. */
  steps: number;
  /**
   * Whether the sun's rays are marched at the frame's full size rather than half.
   *
   * At half size thin blades of grass flicker under temporal antialiasing. A frame upscaled from half its size or less
   * is always marched at full size.
   */
  isFullResolution: boolean;
  /** Most shadowed local lights each pixel marches towards, strongest first; 0 leaves the sun's contact shadows only. */
  lights: number;
};

/** Smoothing of visible colour bands in the sky's gradients. */
export enum ERenderDebandingMode {
  /** The sky unchanged, as X-Ray draws it. */
  OFF = "off",
  /** The sky and its clouds smoothed, by averaging each texel with neighbours less than one colour step apart. */
  SMOOTHED = "smoothed",
}

/** Every `ERenderDebandingMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDebandingMode = `${ERenderDebandingMode}`;

/** Sky debanding settings. */
export type RenderDebandingSettings = {
  /** Smoothing of visible colour bands in the sky and its clouds. */
  mode: RenderDebandingMode;
};

/** Picture a viewport shows: the finished frame, or an intermediate target or measurement of it. */
export enum ERenderDebugView {
  /** The finished frame. */
  FINAL = "final",
  /** Albedo of the G-buffer, unlit. */
  ALBEDO = "albedo",
  /** Gloss, stored in the albedo target's alpha. */
  GLOSS = "gloss",
  /** View-space normal, remapped to colour. */
  NORMAL = "normal",
  /** Baked hemisphere occlusion. */
  HEMI = "hemi",
  /** Baked sun occlusion. */
  SUN = "sun",
  /** Lighting model slice stored in the G-buffer (`material_slice`). */
  MATERIAL = "material",
  /** View distance on a logarithmic scale, dark near and light far. */
  DEPTH = "depth",
  /** Accumulated light of the sun and the lamps. */
  LIGHT = "light",
  /** Ambient occlusion, white where it is off. */
  AMBIENT_OCCLUSION = "ambientOcclusion",
  /** Screen motion of each surface since the last frame: red across, green down, grey when still. */
  MOTION_VECTORS = "motionVectors",
  /** Indirect light as it would light a white surface, black where it is not gathered. */
  INDIRECT_LIGHT = "indirectLight",
  /**
   * Screen-space reflections as traced: the reflected colour, deep blue where a ray missed and the cube is used, black
   * where nothing is traced.
   */
  REFLECTIONS = "reflections",
  /** Reason each reflection ray ended, one colour each (`common/reflection_end.wgsl`), black where nothing is traced. */
  REFLECTION_ENDS = "reflectionEnds",
  /**
   * Texture shift from parallax: across in red and down in green around 0.5, scaled to the march's reach, with full
   * blue.
   *
   * Both are 0.5 on a parallax surface past its range. Other surfaces are a dim grey of their own brightness.
   */
  PARALLAX = "parallax",
  /**
   * Normal-mapped surfaces, coloured by their tangent-space normal as a normal map is, so flat is lavender.
   *
   * Terrain uses the normal maps of its four details. Surfaces without one are red by their brightness.
   */
  NORMAL_MAPS = "normalMaps",
  /**
   * Height maps read by parallax, from black for low to white for high; other surfaces are dim blue.
   *
   * Terrain shows its details' heights weighted by its mask, stored or derived from their normal maps.
   */
  HEIGHT_MAPS = "heightMaps",
  /**
   * Scene luminance in stops around middle grey, one colour a stop.
   *
   * Middle grey is grey, below it is blue and above it green to red, with white at six stops over and black at six
   * under.
   */
  LUMINANCE = "luminance",
  /** Albedo luminance in linear light: grey in the plausible range of 0.03 to 0.9, blue below, red above. */
  ALBEDO_RANGE = "albedoRange",
  /**
   * Number of static surfaces drawn over each pixel, hidden ones included: black for none, then blue, green, yellow
   * and red at eight.
   */
  OVERDRAW = "overdraw",
  /**
   * Times the G-buffer shades each 2 by 2 quad of pixels, once per triangle seen in it, for static surfaces and grass.
   *
   * Blue is once, green twice, yellow three times and red four. A quad shades helper pixels too, so more triangles
   * waste more work. Black means nothing is drawn there, or the device cannot identify a pixel's triangle.
   */
  QUAD_OVERDRAW = "quadOverdraw",
  /**
   * Sun cascade that shades each pixel: one tint a cascade, darker in shadow, grey past the last.
   *
   * Stripes mark the range in which grass cards cast shadows.
   */
  CASCADES = "cascades",
  /** Number of lights in the cluster of each pixel: black for none, then blue, green, yellow and red at sixteen. */
  LIGHTS_PER_CLUSTER = "lightsPerCluster",
  /**
   * Mip at which each surface's base texture is read: green for full size, blue when magnified, yellow to red for
   * smaller mips.
   *
   * Surfaces without a base texture are grey.
   */
  SAMPLED_MIP = "sampledMip",
  /** Accumulated specular of the sun and the lamps, stored in the light target's alpha. */
  SPECULAR = "specular",
  /**
   * Sun stored in the detail slots (`c_dir`), on their ground and tufts, in sixteen greys with darkened slot edges.
   *
   * Empty slots and everything above a slot's height show dim albedo grey.
   */
  DETAIL_SUN = "detailSun",
  /** Hemisphere light stored in the detail slots (`c_hemi`), shown like `DetailSun`. */
  DETAIL_HEMI = "detailHemi",
  /** Lamp light stored in the detail slots (`c_r`, `c_g`, `c_b`) as one colour, shown like `DetailSun`. */
  DETAIL_LIGHT = "detailLight",
  /**
   * Standing cover of each AI map node: the mean of its four directions in sixteen greys, from black covered to white
   * open.
   *
   * Cell edges are darkened. Points off the map or above a node show dim albedo grey.
   */
  AI_HIGH_COVER = "aiHighCover",
  /** Crouching cover of each AI map node, shown like `AiHighCover`. */
  AI_LOW_COVER = "aiLowCover",
  /**
   * Missing neighbours of each AI map node, shown like `AiHighCover`: green for none, then yellow, orange, red and
   * dark red for four.
   */
  AI_LINKS = "aiLinks",
  /**
   * Kind of surface stored in the G-buffer's flags, the first that matches at each pixel.
   *
   * Grass is light green, leaves and tree impostors are deep green, both dimmer where not lit as foliage. Self-lit
   * surfaces are yellow, terrain is brown and steep parallax blue. Others are a dim grey of their albedo, and black
   * means nothing is drawn.
   */
  G_BUFFER_FLAGS = "gBufferFlags",
  /**
   * Masks of FSR: reactivity in red (motion apart from the background, or a plant moved by wind), disocclusion in
   * green, and shading change in blue.
   */
  FSR_MASKS = "fsrMasks",
  /** Trust of FSR in each pixel's history, from black for none to white for full, and red where the history restarts. */
  FSR_HISTORY_TRUST = "fsrHistoryTrust",
  /**
   * Thin-feature locks of FSR: lock strength in green, full where it protects the history from clamping, and new locks
   * in red.
   */
  FSR_LOCKS = "fsrLocks",
  /** Strength at which FSR finds a pixel's luma flickering back to an earlier frame's, which protects its history. */
  FSR_LUMA_INSTABILITY = "fsrLumaInstability",
  /**
   * Share of each pixel that FSR takes from the current frame, from black for none to white for all.
   *
   * It is shown as a square root, which makes the usual small shares visible.
   */
  FSR_FRAME_SHARE = "fsrFrameShare",
}

/** Every `ERenderDebugView` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDebugView = `${ERenderDebugView}`;

/**
 * GPU that every viewport is drawn on, and its capabilities.
 *
 * It changes only when DLSS finishes starting, or when the renderer restarts on another GPU or graphics API.
 */
export type RenderDeviceReport = {
  /** Graphics API in use. */
  backend: RenderBackend;
  /** Name of the GPU. */
  adapter: string;
  /** Driver and its version as the API reports them, for example `NVIDIA 617.14`; `None` when it reports neither. */
  driver: string | null;
  /** Whether it traces rays by hardware ray query, which traced reflections need. */
  hasRayQueries: boolean;
  /** Availability of DLSS super resolution. */
  dlss: RenderDlssAvailability;
  /** Availability of DLSS ray reconstruction. */
  rayReconstruction: RenderDlssAvailability;
};

/**
 * Transform from the scene-referred frame of linear lighting to display colours.
 *
 * Gamma lighting always uses the engine's curve.
 *
 * `Engine` is `x (1 + x / W²) / (1 + x)` per channel, white at 1.7, over display-encoded light. `Agx` (Troy Sobotka)
 * is a log encoding and a sigmoid over a rotated, inset gamut. `PbrNeutral` (Khronos, 2024) leaves out its toe, which
 * darkens the shadows.
 */
export enum ERenderDisplayTransform {
  /**
   * X-Ray's curve, which shows the authored levels as X-Ray does. Each channel clips separately, so bright colours
   * shift to yellow and white.
   */
  ENGINE = "engine",
  /** AgX, Blender's default view since 4.0, whose highlights roll off towards white without a hue shift. */
  AGX = "agx",
  /**
   * Khronos PBR Neutral, which keeps colours unchanged up to near white, then compresses and desaturates them. It
   * suits materials that must look as authored.
   */
  PBR_NEUTRAL = "pbrNeutral",
}

/** Every `ERenderDisplayTransform` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDisplayTransform = `${ERenderDisplayTransform}`;

/** Availability of a DLSS feature, super resolution or ray reconstruction, on a viewport's GPU. */
export enum ERenderDlssAvailability {
  AVAILABLE = "available",
  /** The build has no DLSS, as it was made without the `dlss` feature. */
  UNBUILT = "unbuilt",
  /** The GPU or its driver does not support the feature. */
  UNSUPPORTED = "unsupported",
}

/** Every `ERenderDlssAvailability` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDlssAvailability = `${ERenderDlssAvailability}`;

/** DLSS super resolution model, for every quality mode unless `Default`. */
export enum ERenderDlssPreset {
  /**
   * NVIDIA's choice, which a driver update may change: K for DLAA, Quality and Balanced, M for Performance, L for
   * Ultra Performance.
   */
  DEFAULT = "default",
  /** Transformer model like K, with slightly less ghosting and more flicker. */
  J = "j",
  /** Transformer model with the best image and the highest cost. */
  K = "k",
  /** NVIDIA's model for Ultra Performance. */
  L = "l",
  /** NVIDIA's model for Performance. */
  M = "m",
}

/** Every `ERenderDlssPreset` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDlssPreset = `${ERenderDlssPreset}`;

/** Kind of drawable beside the static scene. */
export enum ERenderDrawableKind {
  /** The grass's tufts. */
  GRASS = "grass",
}

/** Every `ERenderDrawableKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderDrawableKind = `${ERenderDrawableKind}`;

/** Culling result of a drawable kind beside the static scene, on a recent frame. */
export type RenderDrawableReport = {
  kind: RenderDrawableKind;
  /** Instances the cull kept, read back a frame or more late; those past `capacity` were not drawn. */
  drawn: number;
  /** Most instances that the lists hold, 0 while the kind draws nothing. */
  capacity: number;
};

/**
 * Automatic exposure of the engine (`r2_tonemap`).
 *
 * Each frame its average luminance is measured, and the tonemap's scale moves towards `middle_gray / luminance`.
 */
export type RenderExposureSettings = {
  /**
   * Whether exposure adapts to the brightness of the frame (`r2_tonemap`). When off it stays at a daylight value,
   * which the compensation shifts in linear light.
   */
  isEnabled: boolean;
  /** Strength of the adaptation, from 0 for none to 1 for full (`r2_tonemap_amount`). */
  amount: number | null;
  /** Luminance the frame is brought towards (`r2_tonemap_middlegray`). */
  middleGray: number | null;
  /** Lowest luminance used, so a black frame is not brightened without limit (`r2_tonemap_lowlum`). */
  lowLuminance: number | null;
  /** Speed at which exposure follows the frame (`r2_tonemap_adaptation`). */
  adaptation: number | null;
  /** Exposure compensation in stops, in linear light only; positive brightens, negative darkens. */
  compensation: number | null;
  /**
   * Share of the adaptation's brightening that the sky and the fog take, at the anchored light level only.
   *
   * At 1 they brighten as much as the land, as in X-Ray; at 0 a night's sky stays as dark as it is painted.
   */
  skyAdaptation: number | null;
};

/** Type of fog. */
export enum ERenderFogMode {
  /** The weather's distance fog, as in X-Ray. */
  DISTANCE = "distance",
  /**
   * Distance fog that is thicker below a height, tinted towards the sun, with bright parts of the frame blurred into
   * it.
   */
  HEIGHT = "height",
}

/** Every `ERenderFogMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderFogMode = `${ERenderFogMode}`;

/** Settings of the fog beyond the weather's own keys, most of them for the height fog. */
export type RenderFogSettings = {
  /**
   * Type of fog, either the weather's distance fog or one that is also thicker near the ground and tinted towards the
   * sun.
   */
  mode: RenderFogMode;
  /** Distance above and below the world's zero height over which the height fog grows from none to full, in metres. */
  height: number | null;
  /** Extra thickness of the distance fog where the height fog is full; 1 doubles it. */
  density: number | null;
  /** Strength of the sun's colour in the height fog when looking towards the sun. */
  sunColor: number | null;
  /** Strength at which bright parts of the frame blur into the height fog; 0 for none. */
  scattering: number | null;
  /**
   * Fog share at which fogged surfaces start to fade into the sky, reaching it at full fog; height fog only.
   *
   * At 0 they fade by the square of the fog, as in X-Ray, which shows the sky through the middle distance.
   */
  skyFade: number | null;
  /**
   * Share of the fog's colour taken from the sky along the view, at the anchored light level only.
   *
   * At 0 the fog keeps the weather's colour, as in X-Ray; at 1 it takes the sky's alone.
   */
  skyColor: number | null;
};

/** Motion of trees and grass in the wind. */
export enum ERenderFoliageMode {
  /** X-Ray's motion: trees lean with a wind that turns as the weather's `trees_*` keys say, and grass waves in place. */
  SWAY = "sway",
  /** Trunks swing downwind, and a flow field drifting with the weather's wind carries branches and grass. */
  FLOW_FIELD = "flowField",
}

/** Every `ERenderFoliageMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderFoliageMode = `${ERenderFoliageMode}`;

/** Wind motion of trees and grass, and the sunlight on their leaves. */
export type RenderFoliageSettings = {
  /** Motion of trees and grass in the wind, either X-Ray's sway or a flow field that drifts with the wind. */
  mode: RenderFoliageMode;
  /** Lowest wind the foliage moves at, as a share of the strongest wind. */
  minSpeed: number | null;
  /** Drift speed of the grass's flow field. */
  grassSpeed: number | null;
  /** Strength at which the flow field tosses the grass. */
  grassTurbulence: number | null;
  /** Distance the wind pushes the grass downwind. */
  grassPush: number | null;
  /** Height gusts lift the grass by. */
  grassWave: number | null;
  /** Strength of gusts that travel with the wind, calming and driving the foliage and tilting the grass; 0 for none. */
  gusts: number | null;
  /** Distance between two gusts, in metres. */
  gustSpacing: number | null;
  /** Drift speed of the branches' flow field. */
  treesSpeed: number | null;
  /** Swing speed of the trunks. */
  treesTrunk: number | null;
  /** Distance the trunks swing. */
  treesBend: number | null;
  /**
   * Strength of sunlight that shines through leaves and grass from behind; only the flow-field mode draws it. The most
   * passes all the light that a leaf's lit side leaves.
   */
  sssIntensity: number | null;
  /** Share of the sun's colour kept by the light that shines through leaves and grass; 0 leaves it grey. */
  sssColor: number | null;
  /** Share of the sunlight that swaying trees, trunks and leaves alike, block for what stands behind them. */
  shadowStrength: number | null;
};

/** Frame that took clearly longer than the ones before it. Times are in milliseconds. */
export type RenderFrameHitch = {
  cause: RenderHitchCause;
  /** Time since the previous present. */
  frameTime: number | null;
  /** Median frame time of about the last second. */
  usualFrameTime: number | null;
  /** Wait for the window's next image. */
  imageWait: number | null;
  /** Render thread work, without its waits. */
  cpuTime: number | null;
  /** Longest GPU time among the earlier frames that this one could wait for, or `None` when they were not timed. */
  gpuTime: number | null;
};

/** Render thread time a frame by phase, as means in milliseconds over the report's span. */
export type RenderFramePhases = {
  /** Advancing cameras and weathers, passing the world's updates to the scenes, and uploading textures that arrived. */
  update: number | null;
  /** Waiting for the window's next image. */
  acquire: number | null;
  /** Requesting what each view draws with: overlays, weather textures and parallax heights. */
  load: number | null;
  /** Preparing the frame: uniforms, culling arguments, lights, particles and water. */
  prepare: number | null;
  /** Recording the level's passes and the window's own pass. */
  record: number | null;
  /** Preparing the window pass's pipelines for each window's image format. */
  compose: number | null;
  /** Encoding the recorded passes into the graphics API's commands, which wgpu does when an encoder finishes. */
  encode: number | null;
  /** Submitting the encoded frame to the queue. */
  submit: number | null;
  /** Presenting the frame. */
  present: number | null;
};

/** Frame rate limits and presentation of a viewport. */
export type RenderFrameRate = {
  /**
   * Most frames a second; 0 sets no limit.
   *
   * Without a limit, frames follow the display's refresh while `is_vsync` is on, and otherwise come as fast as the
   * host allows.
   */
  limit: number | null;
  /** Most frames a second while the application is in the background, never above `limit`; 0 also keeps `limit` there. */
  backgroundLimit?: number | null;
  /** Whether a frame waits for the display's refresh, which also caps the frame rate at the refresh rate. */
  isVsync: boolean;
};

/**
 * Cost of a viewport's recent frames, sent a few times a second while it draws.
 *
 * The GPU is reported once for all viewports, in `RenderDeviceReport`.
 */
export type RenderFrameReport = {
  /** Presented frames a second over the reported span. */
  framesPerSecond: number | null;
  /** Mean time between presented frames, in milliseconds. */
  frameTime: number | null;
  /** Longest time between two presented frames, in milliseconds. */
  frameTimeMax: number | null;
  /** Each time between two presented frames in the span, in order, in milliseconds. */
  frameTimes: Array<number | null>;
  /** Slow frames whose cause was found in the span, in order; one is reported a few frames late. */
  hitches: Array<RenderFrameHitch>;
  /**
   * Whether the picture was covered in the span, as by a loading view. A span ends where that changes, and what it
   * counted since the last report is left out.
   */
  isCovered: boolean;
  /** Mean render thread work a frame in milliseconds, recording and submitting without the waits. */
  cpuTime: number | null;
  /** Render thread work of each frame in the span, in order, in milliseconds. */
  cpuTimes: Array<number | null>;
  /**
   * Mean GPU time of a frame from its first command to its last, in milliseconds.
   *
   * It does not depend on pass timing, and is `None` when the device cannot measure it.
   */
  gpuTime: number | null;
  /** GPU time of each frame read back in the span, in order, in milliseconds; results arrive a few frames late. */
  gpuTimes: Array<number | null>;
  /**
   * Mean time from reading a frame's camera to the GPU finishing its last command, in milliseconds, or to the end of
   * the hold that shows a rate-limited frame at an even time.
   *
   * It leaves out the present queue and the display's scanout. `None` when the device cannot time frames or match the
   * GPU's clock to the CPU's, which only D3D12 can.
   */
  renderLatency: number | null;
  /** Whether NVIDIA Reflex paced the frames at the time of the report. */
  isReflex: boolean;
  /**
   * Game-to-render latency reported by NVIDIA's driver: mean milliseconds from a frame's simulation start to the GPU
   * finishing it.
   *
   * `None` while Reflex does not pace the frames or the driver has no complete ones yet.
   */
  reflexLatency: number | null;
  /** Render thread time a frame by phase, including the wait for the window's image and presenting. */
  phases: RenderFramePhases;
  /** Render thread cost of each encode group, in recording order. */
  groups: Array<RenderGroupCost>;
  /** Width of the drawn picture, in device pixels. */
  width: number;
  /** Height of the drawn picture, in device pixels. */
  height: number;
  /** Width the scene is rendered at, smaller than `width` when it is upscaled. */
  renderWidth: number;
  /** Height the scene is rendered at. */
  renderHeight: number;
  /** Width the frame is resolved at before it is rescaled to `width`. */
  outputWidth: number;
  /** Height the frame is resolved at before it is rescaled to `height`. */
  outputHeight: number;
  /** Antialiasing in use, which also upscales the frame when it is temporal. */
  antialiasing: RenderAntialiasing;
  /** Whether DLSS ray reconstruction is in use. */
  isRayReconstructed: boolean;
  /** Whether the passes were timed on the GPU over the span. */
  isGpuTimed: boolean;
  /**
   * GPU cost of each pass in frame order, empty while passes are not timed.
   *
   * Copies and acceleration structure builds are missing on devices that only time render and compute passes, such as
   * Apple's GPUs.
   */
  passes: Array<RenderPassCost>;
  /**
   * Pipelines created on first use since the first frame, each of which stalled a frame; shader reloads are not
   * counted.
   */
  latePipelines: number;
  /** Pools and culling of the level's static draws, empty without a level. */
  staticDraws: RenderStaticReport;
  /** Local lights of the level, empty without a level. */
  lights: RenderLightsReport;
  /** Particle systems of the level, empty without a level. */
  particles: RenderParticlesReport;
  /** Drawables beside the static scene, such as the grass; empty without a level. */
  drawables: Array<RenderDrawableReport>;
  /** Render thread time to put the latest sector into the scene, in milliseconds. */
  sectorTime: number | null;
  /** GPU memory in use. */
  memory: RenderMemoryReport;
  /** Reading of the view's spot meter, a frame or more late, or `None` while metering is off. */
  meter: RenderMeterReading | null;
  /** Frame graph of the latest frame, or `None` before the first. */
  graph: RenderGraphReport | null;
  /** Long job that the viewport runs, or `None`. */
  job: RenderViewportJob | null;
};

/** Rendering method of glass. */
export enum ERenderGlassMode {
  /** X-Ray's glass: its texture blended over the scene behind, mixed towards the sky where the glass is thin. */
  BLENDED = "blended",
  /**
   * Physically based glass: it refracts the scene behind, blurs it where dirty, reflects the sky more at grazing
   * angles and shows the sun's highlight.
   */
  REFRACTIVE = "refractive",
}

/** Every `ERenderGlassMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderGlassMode = `${ERenderGlassMode}`;

/** Settings of glass. */
export type RenderGlassSettings = {
  /** Rendering method of glass, either X-Ray's blended texture or physically based glass that refracts and reflects. */
  mode: RenderGlassMode;
  /** Refraction strength of refractive glass: 0 is flat, 1 is the designed bend. */
  refraction: number | null;
};

/** GPU that a backend can draw on. */
export type RenderGpuDescription = {
  gpu: RenderGpu;
  name: string;
  /** Driver and its version as the API reports them, for example `NVIDIA 617.14`, or `None` when it reports neither. */
  driver: string | null;
};

/** Grading of linear lighting's frame in scene-referred light, before the display transform; 1 leaves either unchanged. */
export type RenderGradingSettings = {
  /** Contrast in linear light, as a power of luminance around middle grey; 1 leaves it unchanged. */
  contrast: number | null;
  /** Saturation in linear light, mixed with a colour's own luminance; 0 is grey, 1 is unchanged. */
  saturation: number | null;
};

/** Pass that a viewport's frame ran, as the frame graph placed it. */
export type RenderGraphPass = {
  name: string;
  kind: RenderGraphPassKind;
  /** Encode group the pass is recorded in. */
  group: string;
  /** Render pass it draws in, which neighbouring raster passes may share, or `None` for a pass of another kind. */
  renderPass: number | null;
};

/**
 * Kind of a frame graph pass; `Encoder` records copies and readbacks, and `Bridge` is an encoder pass the graph cannot
 * check.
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
 * Compiled frame graph of a viewport's frame.
 *
 * `passes` holds the viewport's passes and the window's in running order; the other fields cover the whole frame, and
 * `culled` names its dropped passes.
 */
export type RenderGraphReport = {
  passes: Array<RenderGraphPass>;
  culled: Array<string>;
  groups: Array<string>;
  /** Number of render passes in the whole frame. */
  renderPassCount: number;
  transients: Array<RenderGraphTransient>;
  /**
   * Bytes the transients would take without sharing; the pooled fields count the resources they share and the bytes of
   * those.
   */
  transientBytes: number;
  pooledCount: number;
  pooledBytes: number;
};

/**
 * Optimizations of the frame graph, all on by default.
 *
 * Turning one or all of them off helps to find which one causes a difference in a capture.
 */
export type RenderGraphSettings = {
  /** Whether passes whose results nothing reads are dropped. */
  isCulling: boolean;
  /** Whether transients whose lifetimes do not overlap share one texture or buffer. */
  isPooling: boolean;
  /** Whether consecutive raster passes into the same attachments become one render pass. */
  isMerging: boolean;
  /** Whether encode groups are recorded in parallel, each into its own encoder; when off, the whole frame uses one. */
  isGrouping: boolean;
};

/**
 * Transient resource of a frame, as the frame graph placed it.
 *
 * `ordinal` is the pooled texture or buffer of its kind that it shares, and `first` and `last` are the passes it lives
 * between.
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
 * Grass bent aside and down by the camera and by the host's benders (`RenderGrassBender`), by their height over the
 * ground.
 *
 * It follows the interactive grass of Screen Space Shaders (`ssfx_grass_interactive`, `ssfx_int_grass_params_1`). The
 * host has its own setting for the benders it gives.
 */
export type RenderGrassBendingSettings = {
  /** Whether the camera, creatures and shots bend the grass. */
  isEnabled: boolean;
  /** Whether the camera bends the grass around it, as the player does (`ssfx_grass_interactive.x`). */
  isCameraBending: boolean;
  /** Bending radius in metres, around the camera and any bender without its own reach (`ssfx_int_grass_params_1.x`). */
  radius: number | null;
  /** Strength at which grass is pushed aside (`ssfx_int_grass_params_1.y`). */
  horizontal: number | null;
  /** Strength at which grass is pushed down (`ssfx_int_grass_params_1.z`). */
  vertical: number | null;
};

/**
 * Settings of the grass (`CDetailManager`), planted on the GPU around the camera as the engine plants it.
 *
 * The engine's defaults are a radius of 49 metres and a density of 0.6 (`r__detail_radius`, `r__detail_density`).
 */
export type RenderGrassSettings = {
  /** Whether the grass is drawn. */
  isEnabled: boolean;
  /**
   * Spacing of the grass (`r__detail_density`); 0.2 is the densest, 0.99 the sparsest.
   *
   * X-Ray's console allows 0.1. Below 0.2 the widest radius needs more memory than the GPU process can hold, and the
   * renderer crashes.
   */
  density: number | null;
  /** Radius around the camera grass is planted in, in whole metres (`r__detail_radius`). */
  radius: number | null;
  /** Scale of every planted tuft (`r__detail_height`). */
  height: number | null;
  /** Wind motion of trees and grass, and the sunlight on their leaves. */
  foliage: RenderFoliageSettings;
  /**
   * Steepest slope grass is planted on, in degrees, thinning out over the last fifth; 90 plants on any ground, as
   * X-Ray does.
   */
  slopeLimit: number | null;
  /** Whether a tuft stands along the ground's normal rather than straight up. */
  isAligned: boolean;
  /** Bending of the grass by the camera and by things that move through it. */
  bending: RenderGrassBendingSettings;
  /**
   * Whether the grass casts shadows, which it never does in X-Ray.
   *
   * Contact shadows work within the shadow radius. Under ray reconstruction or traced occlusion the grass's shadows
   * from the sun and the lamps are traced. Otherwise only the sun's are drawn, into its nearest cascades
   * (`ssfx_grass_shadows`).
   */
  isShadowed: boolean;
  /**
   * Distance from the camera to which grass casts shadows, in metres, fading over the last fifth.
   *
   * Card shadows also end where their cascades do.
   */
  shadowRadius: number | null;
  /** Share of the light a blade blocks in every grass shadow; 1 shades like a wall, less lets light through. */
  shadowStrength: number | null;
  /**
   * Number of the sun's nearest cascades the grass cards are drawn into; 0 leaves the contact shadows only.
   *
   * The fourth cascade starts past the greatest shadow radius, so 3 is enough.
   */
  shadowCascades: number;
};

/**
 * Render thread cost of a frame graph encode group, as means in milliseconds over the report's span.
 *
 * The groups are recorded and encoded in parallel, so the longest one sets the frame's encoding time.
 */
export type RenderGroupCost = {
  name: string;
  /** Time to record its passes. */
  record: number | null;
  /** Time wgpu takes to encode them, in the encoder's `finish`. */
  finish: number | null;
};

/**
 * Icon that a helper draws at a point with a constant size on screen.
 *
 * It is a cell of the atlas `assets/helpers/icons.png`, made from the Material icon that [`RENDER_HELPER_ICONS`]
 * names.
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
  /** Spawn point known only by its section, before any game config is read. */
  SPAWN_POINT = "spawnPoint",
}

/** Every `ERenderHelperIcon` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderHelperIcon = `${ERenderHelperIcon}`;

/** Helper icon and the `@mui/icons-material` module name of the Material icon it is made from. */
export type RenderHelperIconEntry = {
  icon: RenderHelperIcon;
  material: string;
};

/** Options of the level object helpers a view draws. */
export type RenderHelperOptions = {
  /** Whether helpers are drawn at all. */
  isShown: boolean;
  /** Kinds that are drawn, one bit each, as numbered by `RenderHelperObject::kind`. */
  kinds: number;
  /** Ids of the hidden objects, ascending. */
  hidden: Array<number>;
  /** Ids of the selected objects, ascending; they never fade. */
  selected: Array<number>;
  /** Id of the object under the pointer, which is highlighted and never fades. */
  hovered: number | null;
  /** Visibility of wires hidden behind the scene, from 0 to 1. */
  occludedStrength: number | null;
  /** Multiplier of every kind's draw distance. */
  distanceScale: number | null;
  /** Whether everything except marked models and the selection is dimmed and greyed ("Fade the rest"). */
  isRestFaded: boolean;
};

/** Part of a slow frame that grew the most over its usual time. */
export enum ERenderHitchCause {
  /** The GPU's work. */
  GPU = "gpu",
  /** The render thread's own work. */
  RENDER_THREAD = "renderThread",
  /** The wait for the window's next image while the GPU took no longer than usual, or was not timed. */
  SWAPCHAIN = "swapchain",
  /** Anything else, such as pacing or a present that blocked. */
  OTHER = "other",
}

/** Every `ERenderHitchCause` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderHitchCause = `${ERenderHitchCause}`;

/**
 * Corrections the extended engine applies to the finished frame (`img_corrections` in `combine_2`).
 *
 * The fields are `r__exposure`, `r__gamma`, `r__saturation` and `r__color_grading`, within the ranges
 * `xrRender_console.cpp` registers, so gamma is never zero.
 */
export type RenderImageCorrections = {
  /** Multiplier of the frame's brightness. */
  exposure: number | null;
  /** Gamma of the frame, applied as the power `1 / gamma`; higher brightens the mid tones. */
  gamma: number | null;
  /** Saturation of the frame: 0 is grey, 1 is unchanged. */
  saturation: number | null;
  /** Colour the mid tones are graded towards; black grades nothing. */
  grading: [number | null, number | null, number | null];
};

/** Source of the light that surfaces bounce onto each other. */
export enum ERenderIndirectLightMode {
  /** No bounced light, only the hemisphere and ambient light, as in X-Ray. */
  AMBIENT = "ambient",
  /** Sunlight and lamplight on visible surfaces, bounced once onto the surfaces facing them. */
  SCREEN_SPACE = "screenSpace",
}

/** Every `ERenderIndirectLightMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderIndirectLightMode = `${ERenderIndirectLightMode}`;

/**
 * Screen-space indirect light: one bounce of sunlight and lamplight between visible surfaces.
 *
 * It uses VBAO's search, and shares it when VBAO is the occlusion method. Past a radius of eight metres the steps lie
 * too far apart to follow a surface.
 */
export type RenderIndirectLightSettings = {
  /** Light that surfaces bounce onto each other, either none or one bounce between the surfaces on screen. */
  mode: RenderIndirectLightMode;
  /** Strength of the bounced light; 1 adds all of it, and more makes up for light from off the screen. */
  intensity: number | null;
  /** Radius light is gathered from, in metres; at least the ambient occlusion's radius. */
  radius: number | null;
  /** Search steps beyond the ambient occlusion's radius. */
  steps: number;
};

/** Every `kind` the `RenderLevelHit` union is told apart by, so a switch or a comparison names one. */
export enum ERenderLevelHit {
  /** Surface compiled into the level. */
  SURFACE = "surface",
  /** Object placed by the level's spawn. */
  SPAWN = "spawn",
  /** Helper of a level object, hit within a few pixels of its wire even behind other surfaces. */
  HELPER = "helper",
}

/**
 * Object drawn under a point of a viewport.
 *
 * `point` is where the ray from the eye met it, in renderer space, and `depth` is its distance ahead of the camera
 * along the view in metres.
 */
export type RenderLevelHit =
  /** Surface compiled into the level. */
  | {
      kind: "surface";
      sector: number;
      /** Shader table entry that draws the surface. */
      shaderId: number;
      /** Instanced mesh of the sector, or `None` for its baked geometry. */
      mesh: number | null;
      /** Instance of that mesh, or `None` for baked geometry. */
      place: number | null;
      /** Whether it is a clump of trees drawn as an impostor. */
      isImpostor: boolean;
      point: [number | null, number | null, number | null];
      depth: number | null;
    }
  /** Object placed by the level's spawn. */
  | {
      kind: "spawn";
      /** Index among the level's spawned objects. */
      object: number;
      point: [number | null, number | null, number | null];
      depth: number | null;
    }
  /** Helper of a level object, hit within a few pixels of its wire even behind other surfaces. */
  | {
      kind: "helper";
      /** Id that the helper carries. */
      object: number;
      point: [number | null, number | null, number | null];
      depth: number | null;
    };

/** Versions of the graphics libraries shipped beside the application. */
export type RenderLibraries = {
  /**
   * File version of the DLSS runtime, for example `310.9.1.0`, or `None` when the build has no DLSS or the library is
   * missing.
   */
  dlss: string | null;
};

/**
 * Falloff of lamps at the anchored light level.
 *
 * The authored level always uses the engine's falloff, and the physical level always the inverse square.
 */
export enum ERenderLightFalloff {
  /**
   * Inverse square of the distance to the bulb, brighter near it and dimmer towards the lamp's range. It gives as much
   * light within the range as X-Ray's falloff does.
   */
  PHYSICAL = "physical",
  /** X-Ray's `1 - d²/r²`, which lights rooms evenly. */
  ENGINE = "engine",
}

/** Every `ERenderLightFalloff` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightFalloff = `${ERenderLightFalloff}`;

/**
 * Brightness of linear lighting's sources relative to each other and to daylight.
 *
 * Under `Anchored`, open shade matches the engine's decoded hemisphere and ambient, full sun its decoded sum, and a
 * lamp its decoded colour over the ambient. `Authored` instead decodes the sum of all lights once, as the engine's
 * display does.
 */
export enum ERenderLightLevel {
  /**
   * Weathers and lamps as authored: a night as bright as in X-Ray, and lamps about a thousand times as bright as real
   * ones.
   */
  AUTHORED = "authored",
  /** Authored brightness converted to light that adds linearly, so open shade and full sun each match X-Ray's. */
  ANCHORED = "anchored",
  /**
   * Real-world brightness: nights dim to a fraction of a lux, and lamps and self-lit surfaces match real ones.
   * Exposure never shows the dark more than a few stops under middle grey.
   */
  PHYSICAL = "physical",
}

/** Every `ERenderLightLevel` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightLevel = `${ERenderLightLevel}`;

/** Console multipliers of the weather's light, within the ranges `xrRender_console.cpp` registers. */
export type RenderLightScales = {
  /** Multiplier of the sun's colour (`r2_sun_lumscale`). */
  sun: number | null;
  /** Multiplier of the light from the sky's hemisphere (`r2_sun_lumscale_hemi`). */
  hemi: number | null;
  /** Multiplier of the ambient light (`r2_sun_lumscale_amb`). */
  ambient: number | null;
};

/**
 * Shadowed lamps that scatter light shafts in the froxel volume.
 *
 * `Engine` takes in vanilla the lamps whose spawn or zone asks for shafts, and in the extended engine every described
 * one.
 */
export enum ERenderLightShafts {
  /** The lamps that the level gives shafts, as in X-Ray. */
  ENGINE = "engine",
  /** Every shadowed lamp, with X-Ray's default shafts unless it has its own. */
  SHADOWED = "shadowed",
}

/** Every `ERenderLightShafts` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLightShafts = `${ERenderLightShafts}`;

/** Local lights of a level on the last counted frame. */
export type RenderLightsReport = {
  /** Lit lights in view. */
  inView: number;
  /** Lights in view that are lit with shadows. */
  shadowed: number;
  /** Shadowed lights that draw light shafts. */
  volumetric: number;
  /** Lights in view beyond the most that a frame holds; the farthest are left out. */
  excess: number;
  /** Texels of the shadow atlas in use, out of all. */
  atlas: RenderPoolUse;
  /** Clusters of the view reached by more lights than one holds, and the number of lights they left out in `dropped`. */
  fullClusters: number;
  dropped: number;
};

/**
 * Settings of the level's local lights, which are binned into clusters of the view and drawn in one pass after the
 * sun.
 */
export type RenderLightsSettings = {
  /** Whether lamps and the level's other local lights are drawn. */
  isEnabled: boolean;
  /**
   * Whether the lights of the level file are drawn too, on top of the lightmaps that already hold them. X-Ray draws
   * them only with `r2_allow_r1_lights`.
   */
  isLevelLights: boolean;
  /** Whether the lights that cast shadows in X-Ray cast them. */
  isShadowed: boolean;
  /** Whether shadowed lights scatter light shafts in the froxel volume (`r2_volumetric_lights`). */
  isVolumetric: boolean;
  /** Choice of the shadowed lamps that scatter light shafts, either X-Ray's or every one. */
  shafts: RenderLightShafts;
  /** Strength of every lamp's shafts; 1 is the game's. */
  shaftStrength: number | null;
  /** Falloff of lamps, at the anchored light level only. */
  falloff: RenderLightFalloff;
};

/**
 * Time each part of a viewport's level took to load, in milliseconds since the level began opening.
 *
 * Each is taken in the first frame that sees the part finished, and is `None` until then.
 */
export type RenderLoadDurations = {
  /** Time until every sector was taken in or failed. */
  sectors: number | null;
  /** Time until the model of every spawned object was in the scene. */
  spawn: number | null;
  /** Time until the grass was read. */
  grass: number | null;
  /** Time until the local lights were read. */
  lights: number | null;
  /** Time until the particle systems were read. */
  particles: number | null;
  /** Time until everything was resident, textures included; the whole load. */
  ready: number | null;
};

/** Part of a level that could not be read, with the reason; `name` is a sector's index or a visual's name. */
export type RenderLoadFailure = {
  name: string;
  reason: string;
};

/**
 * Loading progress of a viewport's level.
 *
 * It is sent as `RenderViewportEvent::Load` for the level drawn, and returned by `describe_load` for the level last
 * requested.
 */
export type RenderLoadReport = {
  /** Id of the scene, as returned when the level was shown. */
  scene: number;
  /** Sectors resident on the GPU. */
  sectors: number;
  /** Total sectors of the level. */
  sectorsTotal: number;
  /** Packed size of the resident sectors, in bytes. */
  bytes: number;
  /** Models of the level's objects that were read or failed. */
  models: number;
  /** Total models of the level's objects, 0 until its spawn is read. */
  modelsTotal: number;
  /** Textures that were uploaded or failed. */
  textures: number;
  /** Total textures that the level samples, including light projectors and particles; it grows as they are read. */
  texturesTotal: number;
  /** GPU size of the level's uploaded textures in bytes; a texture shared by several levels counts in each. */
  textureBytes: number;
  /**
   * Whether everything is resident, so the level looks final.
   *
   * This needs every sector, the spawn, grass, lights, particles, skeletons, acceleration structures and textures.
   */
  isReady: boolean;
  /** Time each part took to load, from when the level began opening. */
  durations: RenderLoadDurations;
};

/** Level of detail of static geometry: the engine's screen area thresholds, in pixels of a 90 degree lens. */
export type RenderLodSettings = {
  /** Whether distant trees are drawn as impostors. */
  isImpostors: boolean;
  /**
   * Distance to which full detail is kept; a higher value keeps it farther by lowering every screen size threshold
   * (`r__geometry_lod`).
   */
  geometryLod: number | null;
  /** Screen size below which a clump of trees draws its impostor (`r2_ssa_lod_a`). */
  ssaA: number | null;
  /** Screen size above which a clump of trees draws its trees (`r2_ssa_lod_b`). */
  ssaB: number | null;
  /** Screen size below which an instanced object is not drawn (`r__ssa_discard`). */
  ssaDiscard: number | null;
  /** Screen size above which a progressive mesh is drawn at full detail (`r__ssa_glod_start`). */
  ssaGlodStart: number | null;
  /** Screen size below which a progressive mesh is drawn at its coarsest (`r__ssa_glod_end`). */
  ssaGlodEnd: number | null;
};

/**
 * Low latency mode of the frames of a low-latency window (`RenderWindowHost::is_low_latency`).
 *
 * It shortens the time from input to screen by starting each frame just in time for the GPU, so that none waits in a
 * queue: by NVIDIA Reflex where the driver has it, and by the renderer's own timing on any other GPU. Without such a
 * window every mode acts as `Off`.
 */
export enum ERenderLowLatency {
  /** Each frame starts as soon as it can, so one may wait for the GPU. */
  OFF = "off",
  /** Each frame starts just in time for the GPU. */
  ON = "on",
  /**
   * As `On`, with Reflex also keeping the GPU at its highest clocks, which lowers latency when the CPU limits the frame
   * but uses more power.
   */
  BOOST = "boost",
}

/** Every `ERenderLowLatency` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderLowLatency = `${ERenderLowLatency}`;

/** Request for a level map: an area in engine space seen from directly above, at `width` by `height` pixels. */
export type RenderMapCapture = {
  /** Smallest `x` and `z` of the area in metres, the map's left and bottom edges. */
  minX: number | null;
  minZ: number | null;
  /** Largest `x` and `z` of the area in metres, the map's right and top edges. */
  maxX: number | null;
  maxZ: number | null;
  /** Height range that is drawn, in metres; everything below `bottom` or above `top` is cut away. */
  bottom: number | null;
  top: number | null;
  /** Map size in pixels. */
  width: number;
  height: number;
  /** Supersampling factor of a tile on each side, reduced to the map's pixels afterwards. */
  supersampling: number;
  /** Frames drawn at each tile before the one that is kept, so effects that accumulate over frames settle. */
  settleFrames: number;
  /** Whether grass is planted over each tile; experimental, as the engine's own map (`CDemoRecord`) draws none. */
  isGrassed: boolean;
};

/**
 * GPU memory that the renderer holds, and the GPU's own memory.
 *
 * `reserved` and `sections` need a walk of every allocation, so they are filled only in a report requested with
 * sections.
 */
export type RenderMemoryReport = {
  /**
   * Bytes of the GPU's own memory. `budget` is what the system lets this process hold now, and `used` what it holds,
   * including DLSS and the driver.
   *
   * `None` when the backend or driver does not report them.
   */
  total: number | null;
  budget: number | null;
  used: number | null;
  /** Bytes allocated for the renderer's textures, buffers and targets, or `None` when the backend does not count them. */
  allocated: number | null;
  /**
   * Number of buffers and textures the renderer holds, or `None` when the backend does not count them.
   *
   * A count that stays up after a level closes shows a leak.
   */
  resources: number | null;
  /** Bytes the GPU allocator reserved in its blocks; `None` in a frame report, or when the backend does not report it. */
  reserved: number | null;
  /** Highest `allocated` seen in any report since the renderer started, or `None` when the backend does not count it. */
  peakAllocated: number | null;
  /** Allocated memory by resource name, largest first; empty in a frame report, or when the backend does not report it. */
  sections: Array<RenderMemorySection>;
  /** Streaming pools of the levels' textures and sectors; `None` before they are first swept. */
  texturePool: RenderStreamingPoolReport | null;
  geometryPool: RenderStreamingPoolReport | null;
};

/** GPU memory allocated under one resource name. */
export type RenderMemorySection = {
  /** Name of the resources without its trailing number; "Other" sums up all but the largest. */
  name: string;
  bytes: number;
  count: number;
};

/** Reading of a view's spot meter, averaged over a square of nine by nine texels at its centre. */
export type RenderMeterReading = {
  /** Scene luminance before exposure, in the units the light is drawn in: cd/m² at the physical light level. */
  luminance: number | null;
  /** Exposed luminance in stops relative to middle grey, 0.18; negative is darker. */
  stops: number | null;
  /** Scale that the frame's light was exposed by. */
  exposure: number | null;
  /** Exposure value at ISO 100 that a reflected-light meter would read, or `None` unless the lighting is linear. */
  ev100: number | null;
  /** Albedo luminance of the surfaces in linear light, or `None` when the spot shows only sky. */
  albedo: number | null;
  /** Gloss of the surfaces, as stored in the G-buffer. */
  gloss: number | null;
  /** Luminance of the diffuse light of the sun and the lamps on the surfaces. */
  diffuse: number | null;
  /** Specular light of the sun and the lamps on the surfaces. */
  specular: number | null;
  /** Distance from the camera to the surfaces along the view, in metres. */
  distance: number | null;
};

/** Bloom method and the settings of the mip-chain bloom. */
export type RenderMipChainBloomSettings = {
  /** Bloom method, either X-Ray's or a mip chain that blurs the bright parts over six halving sizes. */
  mode: RenderBloomMode;
  /** Power the finished frame is raised to before it blooms; a higher value leaves only brighter parts glowing. */
  threshold: number | null;
  /** Exposure the bloom is tonemapped at; higher is brighter. */
  exposure: number | null;
  /** Spread of the blur's samples at each halving size, in texels; higher widens the glow. */
  blur: number | null;
  /** Saturation of the bloom: 0 is grey, 1 is unchanged. */
  vibrance: number | null;
  /** Strength of the sky's bloom relative to the rest of the frame. */
  sky: number | null;
};

/**
 * Request for a picture of the one object in a viewport's scene, cut out of its background.
 *
 * The object is turned as asked and fitted to `width` by `height` pixels by its visible extent, not by its bounds.
 */
export type RenderObjectCapture = {
  /**
   * Centre of a sphere that holds everything the object shows, in renderer space.
   *
   * The viewer's distance follows `radius`, so a loose sphere flattens the perspective and fits less finely.
   */
  center: [number | null, number | null, number | null];
  radius: number | null;
  /** Degrees the viewer is turned around the vertical, from the object's renderer `+z` towards its `+x`. */
  yaw: number | null;
  /** Degrees the viewer is raised above the object's middle. */
  pitch: number | null;
  /** Degrees the object is turned counter-clockwise in the picture. */
  roll: number | null;
  /**
   * Field of view that just holds the sphere, in degrees; zero gives an orthographic view.
   *
   * It sets the perspective only, whatever the picture is then fitted to.
   */
  fieldOfView: number | null;
  /** Time at which the object's texture animations are held, in seconds. */
  time: number | null;
  /** Picture size in pixels. */
  width: number;
  height: number;
  /** Share of the picture kept empty along each edge, under 0.5. */
  margin: number | null;
  /** Supersampling factor on each side, reduced to the picture's pixels afterwards. */
  supersampling: number;
  /** Frames drawn before the one that is kept, so effects that accumulate over frames settle. */
  settleFrames: number;
  /**
   * Texture filtering of the picture, independent of the viewports' own.
   *
   * The scene sets which mips load (`RenderAssetSource::get_texture_quality`).
   */
  textureFiltering: RenderTextureFiltering;
  look: RenderObjectLook;
};

/**
 * Studio light of an object picture, distant enough to light the whole object evenly.
 *
 * It is placed relative to the picture, so it stays in place when the object turns.
 */
export type RenderObjectLight = {
  /** Direction of the light around the picture in degrees counter-clockwise: 0 is right, 90 is top. */
  angle: number | null;
  /** Elevation from the picture's plane in degrees: 90 lights from the viewer, negative values from behind the object. */
  elevation: number | null;
  /** Brightness of the light; 0 switches it off. */
  intensity: number | null;
  /** Colour of the light, as red, green and blue. */
  color: [number | null, number | null, number | null];
};

/**
 * Lighting and grading of an object picture: three studio lights over a uniform ambient, occlusion, and the display
 * transform.
 *
 * It uses nothing of the viewport, so a look gives the same picture everywhere.
 */
export type RenderObjectLook = {
  /** Main light, the only one that casts shadows. */
  key: RenderObjectLight;
  /** Light that lifts the shadows of the key light. */
  fill: RenderObjectLight;
  /** Light that separates the object's edge from the background. */
  rim: RenderObjectLight;
  /** Brightness of the uniform ambient light; 0 for none. */
  ambientIntensity: number | null;
  /** Colour of the ambient light, as red, green and blue. */
  ambientColor: [number | null, number | null, number | null];
  /** Strength of light bounced between the object's own surfaces; 0 for none. */
  bounce: number | null;
  /** Strength of reflections of studio light panels around the viewer; 1 is natural, 0 for none. */
  reflections: number | null;
  /** Radius around a point within which geometry darkens it, in metres. */
  occlusionRadius: number | null;
  /** Strength of that darkening; 0 for none. */
  occlusionStrength: number | null;
  /** Space the light is computed in: linear light, or the engine's display values. */
  colorSpace: RenderColorSpace;
  /** Transform that brings linear light to the display. */
  displayTransform: RenderDisplayTransform;
  /** Contrast of linear light before the display transform; 1 leaves it unchanged. */
  contrast: number | null;
  /** Saturation of linear light before the display transform; 0 is grey, 1 is unchanged. */
  saturation: number | null;
  /** Sharpening applied after the picture is reduced to its pixels; 0 for none. The live view does not show it. */
  sharpness: number | null;
  /**
   * Multiplier of additive glow, which covers nothing; 1 keeps the brightness it adds over black.
   *
   * A higher value keeps a glow visible over a light background.
   */
  glow: number | null;
};

/** Every `kind` the `RenderOverlay` union is told apart by, so a switch or a comparison names one. */
export enum ERenderOverlay {
  /** Line segments in renderer space, `width` CSS pixels wide, with a colour at each end. */
  LINES = "lines",
  /**
   * Filled triangles in renderer space, seen from both sides, drawn under the other overlays and hidden by the scene
   * in front of them. Those that lie on a surface show whole.
   */
  TRIANGLES = "triangles",
  /** Disc in the sky at the light's position, `size` CSS pixels across. */
  SUN = "sun",
  /** Points in renderer space, drawn as discs `size` CSS pixels across. */
  POINTS = "points",
  /** Bones of every skinned model in its current pose, as segments `width` CSS pixels wide. */
  SKELETON = "skeleton",
}

/**
 * Helper drawn over a viewport's frame, unlit and in its raw colours.
 *
 * Sizes are in CSS pixels, scaled by `RenderViewportLayout::scale`, so they look alike on every display. The far plane
 * does not clip overlays.
 */
export type RenderOverlay =
  /** Line segments in renderer space, `width` CSS pixels wide, with a colour at each end. */
  | {
      kind: "lines";
      segments: Array<RenderOverlaySegment>;
      width: number | null;
      /** Whether the scene hides lines behind it. */
      isDepthTested: boolean;
    }
  /**
   * Filled triangles in renderer space, seen from both sides, drawn under the other overlays and hidden by the scene
   * in front of them. Those that lie on a surface show whole.
   */
  | {
      kind: "triangles";
      triangles: Array<
        [
          [number | null, number | null, number | null],
          [number | null, number | null, number | null],
          [number | null, number | null, number | null],
        ]
      >;
      color: [number | null, number | null, number | null];
      /** Share of the frame behind them they cover, from 0 to 1. */
      opacity: number | null;
    }
  /** Disc in the sky at the light's position, `size` CSS pixels across. */
  | { kind: "sun"; color: [number | null, number | null, number | null]; size: number | null }
  /** Points in renderer space, drawn as discs `size` CSS pixels across. */
  | {
      kind: "points";
      positions: Array<[number | null, number | null, number | null]>;
      color: [number | null, number | null, number | null];
      size: number | null;
      /** Whether the scene hides points behind it. */
      isDepthTested: boolean;
    }
  /** Bones of every skinned model in its current pose, as segments `width` CSS pixels wide. */
  | {
      kind: "skeleton";
      color: [number | null, number | null, number | null];
      width: number | null;
      /** Whether the scene hides bones behind it. */
      isDepthTested: boolean;
    };

/** Line segment of an overlay: its ends in renderer space and the raw colour at each. */
export type RenderOverlaySegment = {
  ends: [[number | null, number | null, number | null], [number | null, number | null, number | null]];
  colors: [[number | null, number | null, number | null], [number | null, number | null, number | null]];
};

/** Background the page shows through transparent areas around its viewports. */
export type RenderPageBackdrop = {
  /**
   * Boxes from the outermost in, each painted over the ones before it; the first fills the window whatever its
   * rectangle.
   */
  planes: Array<RenderPagePlane>;
  gradient: RenderPageGradient | null;
};

/** Linear gradient over a box of the page, as CSS `linear-gradient(angle, from, to)` paints it over a colour. */
export type RenderPageGradient = {
  /** Painted box, in device pixels of the window's client area. */
  rect: RenderRect;
  /** Angle in degrees clockwise from pointing up, as in CSS. */
  angle: number | null;
  /** First and last colours, as sRGB channels and alpha from 0 to 1. */
  from: [number | null, number | null, number | null, number | null];
  to: [number | null, number | null, number | null, number | null];
};

/** Box of the page with a background under a viewport, which the renderer paints for it. */
export type RenderPagePlane = {
  /** Visible part of the box after clipping by its parents, in device pixels of the window's client area. */
  rect: RenderRect;
  /** Corner radii in device pixels, in CSS order: top left, top right, bottom right, bottom left. */
  radii: [number | null, number | null, number | null, number | null];
  color: RenderColor;
  /** Whether the page's gradient is painted over the colour. */
  hasGradient: boolean;
};

/** Parallax method of the level's surfaces. */
export enum ERenderParallaxMode {
  /** X-Ray's steep parallax, on level surfaces whose texture asks for it and never on terrain. */
  STEEP = "steep",
  /**
   * Parallax occlusion, on terrain too: its layers are marched over their detail heights, shadow themselves and blend
   * by height.
   */
  OCCLUSION = "occlusion",
}

/** Every `ERenderParallaxMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderParallaxMode = `${ERenderParallaxMode}`;

/** Settings of parallax, the depth that surfaces show from their height maps. */
export type RenderParallaxSettings = {
  /**
   * Parallax method of the level's surfaces, either X-Ray's steep parallax or parallax occlusion, which also covers
   * terrain.
   */
  mode: RenderParallaxMode;
  /** Whether level surfaces whose texture asks for it draw steep parallax (`r2_steep_parallax`). */
  isSteep: boolean;
  /** Most steps of an occlusion march, taken at grazing angles; looking straight down takes three. */
  steps: number;
  /** Distance to which parallax occlusion is drawn on terrain, in metres, fading over the last fifth. */
  range: number | null;
  /** Depth of parallax occlusion on terrain, in the detail's texture coordinates. */
  height: number | null;
  /** Whether a march is refined by halving its last step three times. */
  isRefined: boolean;
  /** Strength of the shadow the relief casts into its own hollows, from 0 for none to 1 for full. */
  shadow: number | null;
  /** Strength of blending terrain layers by height, so the highest shows through; 0 blends by the terrain mask alone. */
  blending: number | null;
  /**
   * Darkness of the hollows in the relief and of the pores its smoothing fills; 1 is the designed strength, 0 for none,
   * 2 the most.
   */
  cavity: number | null;
  /**
   * Depth of parallax occlusion on level surfaces whose texture asks for parallax, in its own texture coordinates.
   *
   * It is held to 20 cm where a repeat of the texture spans so far that it would reach deeper.
   */
  surfaceHeight: number | null;
  /** Distance to which parallax occlusion is drawn on level surfaces, in metres. */
  surfaceRange: number | null;
  /**
   * Width of the slope that ragged edges in a level surface's heights are smoothed to, as a share of the relief's
   * depth; 0 keeps the heights as authored.
   *
   * The width is taken up to a whole mip level, so it changes at a doubling.
   */
  surfaceSmoothing: number | null;
};

/** Particle systems of a level over the report's span. */
export type RenderParticlesReport = {
  /** Effects that are playing; each effect of a group counts. */
  effects: number;
  /** Living particles of those effects. */
  particles: number;
  /** Effects updated on the last counted frame, drawn or scheduled. */
  simulated: number;
  /** Effects drawn on the last frame counted. */
  drawn: number;
  /** Mean time a frame spent simulating them on the render thread's workers, in milliseconds. */
  simulationTime: number | null;
};

/** GPU cost of one pass in a viewport's frames. */
export type RenderPassCost = {
  /** Name of the pass in the frame. */
  name: string;
  /** Mean GPU time a frame in milliseconds over the report's span; a frame without the pass counts as zero. */
  gpuTime: number | null;
};

/** Use of a pool of records: entries held, and entries it has room for before it grows. */
export type RenderPoolUse = {
  used: number;
  capacity: number;
};

/** Rendering method of falling rain. */
export enum ERenderRainDropsMode {
  /** X-Ray's streaks: the rain texture tinted by the weather's rain colour. */
  STREAKS = "streaks",
  /**
   * Thin drops that refract a blurred copy of the scene and glint with the light around them, with splashes that
   * refract the surface they land on. They fall slower where the camera looks.
   */
  REFRACTIVE_DROPS = "refractiveDrops",
}

/** Every `ERenderRainDropsMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderRainDropsMode = `${ERenderRainDropsMode}`;

/** Whether rain also leaves puddles; the engine's own surface wetting is drawn in both modes. */
export enum ERenderRainMode {
  /** X-Ray's wet surfaces only: splashes and running water near the camera, only while it rains. */
  WET_SURFACES = "wetSurfaces",
  /**
   * Puddles as well, on flat, low terrain: they fill with the rain, drain after it and reflect as the reflection
   * settings say.
   */
  PUDDLES = "puddles",
}

/** Every `ERenderRainMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderRainMode = `${ERenderRainMode}`;

/**
 * Settings of falling rain, wet surfaces and puddles.
 *
 * At the farthest `ring_distance` a ring is a pixel or two wide, and at half size its waves still span a few texels.
 * `distance` stops at the widest grass radius. At the highest `pace` a moderate rain fills puddles in seconds.
 */
export type RenderRainSettings = {
  /** Wetness that rain leaves, either X-Ray's wet surfaces alone or puddles as well. */
  mode: RenderRainMode;
  /**
   * Rendering method of falling rain, either X-Ray's streaks or drops that refract the scene; independent of the
   * wetness it leaves.
   */
  drops: RenderRainDropsMode;
  /** Side of the square around the camera in which refractive drops fall, in metres; they thin out past 15 metres. */
  dropSquare: number | null;
  /** Distance to which rings of refractive drops ripple water and puddles, in metres, fading over the last fifth. */
  ringDistance: number | null;
  /** Strength of the rings of refractive drops; 1 is the designed strength. */
  ringStrength: number | null;
  /** Width of the rings of refractive drops and the length of their waves; 1 is the designed size. */
  ringSize: number | null;
  /** Share of puddle sites that hold a puddle: 0 for none, 1 for about 7 in 10, 2 for nearly all. */
  puddles: number | null;
  /** Strength of the puddles' reflections; 0.4 reflects as water does. */
  reflectivity: number | null;
  /** Strength of rain ripples on puddles; 1 is the designed strength. */
  ripples: number | null;
  /** Speed at which the level wets and dries and its puddles fill and drain, as a multiple of the game's. */
  pace: number | null;
  /** Distance to which puddles are drawn, in metres, fading over the last sixth. */
  distance: number | null;
  /** Whether puddles fill the relief of parallax-occluded ground from its hollows up, with shores that follow it. */
  isReliefFlooded: boolean;
};

/**
 * DLSS ray reconstruction model, for every quality mode unless `Default`.
 *
 * `Default` uses E under linear lighting, as F there breaks dark foliage against a bright sky into coloured blotches,
 * and D holds sun glints on moving water for seconds.
 */
export enum ERenderRayReconstructionPreset {
  /** NVIDIA's choice, which a driver update may change, but model E in linear light. */
  DEFAULT = "default",
  /** Transformer model of DLSS 4, the one games ship. */
  D = "d",
  /** Another model of DLSS 4, not described in NVIDIA's guides. */
  E = "e",
  /** Second-generation transformer model of DLSS 4.5, NVIDIA's current choice. */
  F = "f",
}

/** Every `ERenderRayReconstructionPreset` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderRayReconstructionPreset = `${ERenderRayReconstructionPreset}`;

/** Rectangle of a window's client area, in device pixels from its top left corner. */
export type RenderRect = {
  x: number;
  y: number;
  width: number;
  height: number;
};

/** Reflections of glossy surfaces. */
export enum ERenderReflectionMode {
  /** X-Ray's reflections, read from the sky's cube along the reflected direction and weighted by the surface's gloss. */
  CUBE_MAP = "cubeMap",
  /**
   * Reflections of what is on screen, found by a ray over the frame's depth. A ray that hits nothing falls back to the
   * reflection probe.
   */
  SCREEN_SPACE = "screenSpace",
}

/** Every `ERenderReflectionMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderReflectionMode = `${ERenderReflectionMode}`;

/**
 * Resolution of the reflection probe, a cube of the level around the camera that reflections read when a ray hits
 * nothing on screen.
 *
 * A higher one sharpens distant reflections, but takes more memory and more time each frame.
 */
export enum ERenderReflectionProbeResolution {
  /** 256 texels a side and 12 MB, for soft reflections. */
  R256 = "r256",
  /** 512 texels a side and 50 MB, about a seventh of the frame's detail at the default field of view. */
  R512 = "r512",
  /** 1,024 texels a side and 200 MB, the cost of a planar reflection. */
  R1024 = "r1024",
}

/** Every `ERenderReflectionProbeResolution` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderReflectionProbeResolution = `${ERenderReflectionProbeResolution}`;

/** Settings of reflections: on glossy surfaces, on refractive water, and the ray tracing that both fall back to. */
export type RenderReflectionSettings = {
  /** Reflections of the ground, puddles and other glossy surfaces, either X-Ray's sky cube or a trace over the screen. */
  mode: RenderReflectionMode;
  /** Multiplier of the surfaces' reflections; 1 follows the material. */
  intensity: number | null;
  /** Longest reflection ray in metres, for the surfaces and the water; past 200 a ray leaves the frame before its end. */
  distance: number | null;
  /**
   * Distance to which rain makes the ground glossy enough to reflect, in metres, fading over the last fifth; X-Ray
   * wets 25 metres.
   */
  reach: number | null;
  /** Resolution the surfaces' rays are traced at. */
  traceSize: RenderTraceSize;
  /** Most cells of the depth pyramid a surface's ray crosses; a rough surface's ray crosses half as many. */
  steps: number;
  /** Resolution of the reflection probe, read by rays that hit nothing on screen. */
  probe: RenderReflectionProbeResolution;
  /** Brightness of the sky's highlights in traced reflections; 1 matches the sky as X-Ray shows it. */
  skyGain: number | null;
  /**
   * Highest roughness that is traced, fading over the last third into the prefiltered sky that rougher surfaces
   * reflect.
   */
  traceRoughness: number | null;
  /**
   * Whether dry surfaces that reflect only a dielectric's 4% are traced.
   *
   * When off they reflect the prefiltered sky until rain wets them, and only metal and glass-like surfaces are traced.
   */
  isDryTraced: boolean;
  /**
   * Whether dim, blurred or rough reflections trace fewer rays and fill the rest from their neighbours.
   *
   * It saves most at the full trace size and under ray reconstruction, where every pixel would trace.
   */
  isRayBudgeted: boolean;
  /** Whether refractive water reflects the screen; when off it reflects the sky cube only. */
  isWaterReflected: boolean;
  /** Steps of the water's march over the screen. */
  waterSteps: number;
  /**
   * Whether reflection rays that miss on screen are traced against the level's static geometry.
   *
   * A hit is lit and replaces the sky, on the surfaces and the water while each reflects. A GPU without ray tracing
   * reflects the sky.
   */
  isTraced: boolean;
  /**
   * Frames between traced rays of a pixel that misses on screen; the last result is kept in between.
   *
   * A higher interval costs less but refreshes reflections later.
   */
  traceInterval: number;
  /**
   * Whether the water traces every pixel every frame while missed rays are traced, so it reflects things the screen
   * cannot show, such as the underside of a pipe.
   *
   * It costs one ray for each water pixel, and includes the grass near the camera. When off, the screen is used first
   * and only its misses are traced, at the trace interval.
   */
  isWaterFullyTraced: boolean;
};

/** Settings of refractive water. */
export type RenderRefractiveWaterSettings = {
  /** Distance the waves shift the scene under the water. */
  refraction: number | null;
  /** Murkiness; higher clouds the water into its own colour at a smaller depth. */
  turbidity: number | null;
  /** Depth over which the water's edge fades into the ground, in metres. */
  softBorder: number | null;
  /** Strength of the reflection, on top of Fresnel; 0 for none. */
  reflectivity: number | null;
  /** Blur of the reflection. */
  reflectionBlur: number | null;
  /** Share of noise that mixes the clear reflection into the blurred one. */
  blurNoise: number | null;
  /** Saturation of the reflection: 0 is grey, 1 is unchanged. */
  vibrance: number | null;
  /** Brightness of the sun's highlight. */
  specular: number | null;
  /** Brightness of the caustics on the bottom. */
  caustics: number | null;
  /** Height of the waves in the parallax; 0 draws the water flat. */
  parallaxHeight: number | null;
  /** Strength of rain ripples; 0 for none. */
  ripples: number | null;
  /** Speed of every scrolling texture; 1 is the designed speed, 0 stops the water. */
  flow: number | null;
  /** Speed the water keeps without wind; 1 is the designed speed, 0 stops it in still air. */
  calmFlow: number | null;
  /**
   * Strength of the measures that hide the textures' repeat; 0 leaves it visible.
   *
   * They tile the second layer differently, fade in a broad layer with distance, and bend and mix the colour reads.
   */
  variation: number | null;
};

/** Number of a retain, which keeps the renderer's GPU running while no viewport draws. */
export type RenderRetainId = number;

/** Quality mode of the upscaler, by the ratio of the viewport's side to the drawn side. */
export enum ERenderScale {
  /** The viewport's own size. */
  NATIVE = "native",
  /** About three quarters of each side, a ratio of 1.3. */
  ULTRA_QUALITY = "ultraQuality",
  /** Two thirds of each side, a ratio of 1.5. */
  QUALITY = "quality",
  /** About 59% of each side, a ratio of 1.7. */
  BALANCED = "balanced",
  /** Half of each side, a ratio of 2. */
  PERFORMANCE = "performance",
  /** A third of each side, a ratio of 3. */
  ULTRA_PERFORMANCE = "ultraPerformance",
}

/** Every `ERenderScale` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderScale = `${ERenderScale}`;

/** Options of a viewport screenshot, which leaves out overlays and the selection's outline. */
export type RenderScreenshot = {
  /** Whether the helpers of level objects are drawn over the picture, as the window draws them. */
  isHelped: boolean;
};

/** Selected part of a viewport's level, drawn with an outline, and with a box too for a spawned object. */
export type RenderSelection = {
  target: RenderSelectionTarget;
  /** Colour of the outline in sRGB, each channel from 0 to 1. */
  color: [number | null, number | null, number | null];
};

/** Every `kind` the `RenderSelectionTarget` union is told apart by, so a switch or a comparison names one. */
export enum ERenderSelectionTarget {
  /** Spawned object, by its index among the level's spawned objects. */
  SPAWN = "spawn",
  /**
   * Compiled surface: one instance of a sector's instanced mesh, or the sector's baked geometry of one shader table
   * entry.
   */
  SURFACE = "surface",
}

/** Part of a level that a selection names, as a pick returns it. */
export type RenderSelectionTarget =
  /** Spawned object, by its index among the level's spawned objects. */
  | { kind: "spawn"; object: number }
  /**
   * Compiled surface: one instance of a sector's instanced mesh, or the sector's baked geometry of one shader table
   * entry.
   */
  | { kind: "surface"; sector: number; shaderId: number; mesh: number | null; place: number | null };

/**
 * Request for consecutive frames of a viewport, a fixed time step apart, each read back as a screenshot with its
 * G-buffer flags.
 *
 * The sequence runs on its own clock and first restarts everything the view carries between frames, such as the wind's
 * drift and the temporal history. Two sequences from the same time therefore draw the same scene.
 */
export type RenderSequenceCapture = {
  /** Scene time of the first frame, in seconds since the level began opening. */
  at: number | null;
  /** Seconds between two frames. */
  step: number | null;
  /** Frames drawn after the restart and before the first one read back, so effects that accumulate over frames settle. */
  warmUpFrames: number;
  /** Number of consecutive frames read back. */
  frames: number;
  /**
   * Jittered samples drawn for each frame of a reference sequence, or `None` for the frames as the view resolves them.
   *
   * A reference draws the samples unresolved, at the viewport's own size and with the clock held. Their average is the
   * result an ideal temporal resolve converges to.
   */
  temporalSamples: number | null;
};

/** Settings shared by every viewport of the renderer. */
export type RenderSettings = {
  frameRate: RenderFrameRate;
  /** Low latency mode for the frames of a low-latency window; the frame rate limit applies in every mode. */
  lowLatency: RenderLowLatency;
  /** Whether each pass is timed on the GPU, on devices that support timestamps. */
  isGpuTimed: boolean;
  /** Cores that the render thread and its recording pool may run on. */
  threadAffinity: RenderThreadAffinity;
  /** Optimizations of the frame graph. */
  graph: RenderGraphSettings;
  /**
   * Graphics API to draw with.
   *
   * One that cannot start falls back to the first that does. The `XRF_RENDER_BACKEND` environment variable overrides
   * the setting.
   */
  backend: RenderBackend | null;
  /**
   * GPU to draw with, one of the adapters the host lists.
   *
   * One that the backend does not have falls back to the backend's high-performance adapter.
   */
  gpu: RenderGpu | null;
  /**
   * Least GPU time each frame gives to work that can wait, in milliseconds.
   *
   * That work is drawn once in several frames, such as shadow cascades, top-down maps, the reflection probe and the
   * sky's refill. A frame held to a limit or to vsync also gives its spare time, up to the most this setting allows.
   */
  timeSliceBudget: number | null;
  /** Texture filtering of the level's surfaces in every viewport; object pictures have their own. */
  textureFiltering: RenderTextureFiltering;
  /**
   * Largest size the textures are loaded at, in place of X-Ray's `texture_lod`; object pictures have their own.
   *
   * A texture covering a whole level, such as a lightmap, or packing many pictures, such as sprites, is kept whole.
   */
  textureQuality: RenderTextureQuality;
  /**
   * Whether the levels' textures keep only the mips their views need in GPU memory, rather than every mip.
   *
   * The mips a view needs are loaded before it comes near enough to show them, so the picture stays the same.
   */
  isTextureStreaming: boolean;
  /** GPU memory for the levels' textures and geometry. */
  streamingPools: RenderStreamingPools;
};

/**
 * Progress of a viewport's view towards showing the camera cuts its host numbered (`WorldHostView::cut`).
 *
 * It is sent as `RenderViewportEvent::Settle` on every change. A host that covers a cut waits until `settled` reaches
 * that cut's number. A newly shown scene starts at 0.
 *
 * While `is_hidden` no frame is drawn and nothing settles, so the host waits for the scene to be ready instead. The
 * first frame drawn afterwards counts as a cut.
 */
export type RenderSettleReport = {
  /** Id of the scene, as returned when the level was shown. */
  scene: number;
  /**
   * Number of the latest cut that is completely drawn, or 0 before any.
   *
   * Every cache is then complete and every part of the scene is ready (`RenderLoadReport::is_ready`).
   */
  settled: number;
  /**
   * Whether the view draws no frames now, because its window is hidden (on macOS also when covered) or the view has no
   * layout.
   */
  isHidden: boolean;
};

/**
 * Settings of the sun's shadow: cascades of maps, each a square of the level seen from the sun.
 *
 * The engine draws three cascades, 20, 40 and 160 metres wide, at 2048 texels (`render_phase_sun.cpp`,
 * `r2_smap_size`).
 */
export type RenderShadowSettings = {
  /** Whether the sun casts shadows, which its light shafts and contact shadows need. */
  isEnabled: boolean;
  /** Width of each cascade in metres, nearest first; one to four cascades. */
  cascades: Array<number | null>;
  /** Width and height of each cascade's map, in texels. */
  resolution: number;
  /** Reach of the shadow filter in texels each way: 0 compares the four around the point, 1 a 3 by 3 square. */
  filter: number;
  /** Offset of a point along its normal before it is compared, in texels of its cascade; it prevents self-shadowing. */
  bias: number | null;
  /** Width of the band at a cascade's edge that blends into the next one, as a share of the cascade's width. */
  blend: number | null;
  /**
   * Whether the farther cascades are redrawn on fewer frames, at most every 2nd, 4th and 8th for the second to the
   * fourth.
   *
   * Their swaying trees are then also redrawn in larger parts on frames of their own, and the grass's shadows skip the
   * frames that still leave them redrawn 60 times a second.
   */
  isStaggered: boolean;
  /**
   * Most redraws of each cascade's swaying trees a second, nearest first; the last value also covers any cascade after
   * it.
   *
   * A lower rate costs less, but the trees' shadows move in visible steps. Each redraw is spread over the frames of
   * its interval.
   */
  swayRates: Array<number | null>;
  /** Number of nearest cascades whose trees keep swaying; the farther ones keep the trees as last drawn. */
  swayCascades: number;
  /**
   * Most redraws of a cascade a second for the turning sun alone.
   *
   * The sun redraws a cascade once its longest shadow has moved half a texel, which under a low sun is many times a
   * second. A lower rate costs less then, but shadows creep in larger steps.
   */
  sunRate: number | null;
  /** Contact shadows; the sun's are drawn only while its cascades are, the local lights' always. */
  contact: RenderContactShadowSettings;
};

/** Parts of a scene a view shows, which also decide the passes its frame graph declares. */
export type RenderShowFlags = {
  /** Whether the weather's sky is drawn, rather than a plain backdrop. */
  isSkyVisible: boolean;
  /** Whether the weather's clouds are drawn over the sky. */
  isClouded: boolean;
  /** Whether distant surfaces fade into the sky's haze rather than into the sky itself. */
  isSkyHazed: boolean;
  /** Whether the weather's fog is drawn. */
  isFogged: boolean;
  /** Whether the sun's lens flares are drawn (`disable_lens_flare 0`); its sprite and gradient are always drawn. */
  isLensFlared: boolean;
  /** Whether the sun scatters light shafts in the froxel volume (`r2_sun_shafts`). */
  isSunShafted: boolean;
  /** Whether the level's wall marks are drawn. */
  isWallmarked: boolean;
  /** Whether the level's particle systems play and are drawn. */
  isParticled: boolean;
  /** Whether surfaces cut out and blend as their shaders ask; when off they are drawn solid. */
  isAlphaVisible: boolean;
  /**
   * Whether calibration props are drawn ahead of the camera's position when they were first shown.
   *
   * They are a sphere with a grey card's albedo, a white sphere, a metal mirror and a colour chart, lit as the level's
   * surfaces are.
   */
  isCalibrationVisible: boolean;
  /**
   * Whether a viewport without a scene draws a ground grid under a plain sky; when off it shows the window's clear
   * colour.
   */
  isGridVisible: boolean;
};

/** Pool use of a level's static draws, and the results of the camera's culling. */
export type RenderStaticReport = {
  /** Draw slots, one for each draw. */
  slots: RenderPoolUse;
  /** Places of the static draws. */
  places: RenderPoolUse;
  /** Rows that the instance cull tests, one for each place of a spawned model. */
  rows: RenderPoolUse;
  /** Impostors of tree clumps. */
  lods: RenderPoolUse;
  /** Clusters of the static draws. */
  clusters: RenderPoolUse;
  /** Movable spawned objects, drawn every frame outside the scene caches. */
  movableObjects: number;
  /** Entries in the camera's visible list. */
  surfaceList: RenderPoolUse;
  /** Indirect draws that the camera's static batches issue a frame. */
  commands: number;
  /** Clusters the camera draws, and their triangles. */
  keptClusters: number;
  keptTriangles: number;
  /** Clusters inside the frustum but hidden behind the depth, and their triangles. */
  occludedClusters: number;
  occludedTriangles: number;
};

/** State of a streaming pool (`RenderStreamingPools`), in bytes. */
export type RenderStreamingPoolReport = {
  /** Budget of the pool, set or sized from the driver's budget. */
  size: number;
  /** Bytes held, in use and released. */
  held: number;
  /**
   * Bytes held that no level uses, kept in case a level opens again: textures no scene samples and sectors of released
   * scenes.
   */
  released: number;
};

/**
 * GPU memory budgets for the levels' streamed data.
 *
 * Data that no level uses stays in case it is needed again: that of the last level left, and textures while the budget
 * has room. The oldest is released first, once the budget is passed or the GPU runs short. Data in use is never
 * released, so the levels in use may exceed the budget; their streamed textures then drop their largest mips.
 */
export type RenderStreamingPools = {
  /**
   * GPU memory for the level textures, in MiB. Past it, streamed textures are drawn with fewer mips.
   *
   * Unset, it is nine tenths of what the GPU's driver budgets beyond everything else in use, at least 1,024 MiB.
   */
  textures: number | null;
  /**
   * GPU memory for the geometry of the levels' sectors, in MiB; geometry in use may exceed it.
   *
   * Unset, it is a twelfth of the memory the GPU's driver budgets, at least 512 MiB.
   */
  geometry: number | null;
};

/** Density of the sun's light shafts; a view switches them on through `RenderShowFlags::is_sun_shafted`. */
export type RenderSunShafts = {
  /** Lowest density of the shafts, whatever the weather sets; 0 keeps the weather's (`r2_sunshafts_min`). */
  minimum: number | null;
};

/** Source of the surfaces' albedo colour. */
export enum ERenderSurfaceColor {
  /** The surface's own textures. */
  TEXTURED = "textured",
  /** One grey for every surface, which shows shape and light alone. */
  CLAY = "clay",
  /** A tint of the surface's shader table entry, which tells neighbouring surfaces apart. */
  SHADER = "shader",
}

/** Every `ERenderSurfaceColor` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderSurfaceColor = `${ERenderSurfaceColor}`;

/** Layout of the detail textures on a level's terrain. */
export type RenderTerrainSettings = {
  /** Tiling method of the detail textures; the other fields shape hex tiling only. */
  tiling: RenderTerrainTiling;
  /**
   * Density of the hexagon grid; higher makes smaller hexagons.
   *
   * At 2 the hexagon corners are about a seventh of a detail's repeat apart, small enough to scatter fine repeated
   * features instead of moving whole rows of them.
   */
  scale: number | null;
  /**
   * Largest turn of each copy, where 1 is up to half a turn either way.
   *
   * Details have light and shade painted in, which turns with them, so even 0.2 can mottle the ground with hexagons
   * lit from different sides.
   */
  rotation: number | null;
  /**
   * Sharpness of the seams between copies; lower blends them wider and blurrier, higher keeps each copy whole. The hex
   * tiling demo uses 7.
   */
  sharpness: number | null;
};

/**
 * Tiling of a terrain's four detail textures over the ground.
 *
 * Hex tiling is Mikkelsen's ("Practical Real-Time Hex-Tiling", JCGT 2022).
 */
export enum ERenderTerrainTiling {
  /** Plain repeat every few metres, as in X-Ray. */
  ENGINE = "engine",
  /**
   * Hex tiling, which hides the repeat: each texture is read in three randomly offset and turned copies, blended over
   * a grid of hexagons.
   */
  HEX_TILING = "hexTiling",
}

/** Every `ERenderTerrainTiling` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTerrainTiling = `${ERenderTerrainTiling}`;

/**
 * Texture filtering of a level's surfaces: trilinear, or anisotropic with up to the named number of samples.
 *
 * Anisotropic filtering keeps ground and walls sharp at grazing angles.
 */
export enum ERenderTextureFiltering {
  /** Trilinear filtering, which blurs surfaces seen at grazing angles. */
  TRILINEAR = "trilinear",
  /** Anisotropic filtering with up to 2 samples. */
  ANISOTROPIC2 = "anisotropic2",
  /** Anisotropic filtering with up to 4 samples. */
  ANISOTROPIC4 = "anisotropic4",
  /** Anisotropic filtering with up to 8 samples. */
  ANISOTROPIC8 = "anisotropic8",
  /** Anisotropic filtering with up to 16 samples, the sharpest. */
  ANISOTROPIC16 = "anisotropic16",
}

/** Every `ERenderTextureFiltering` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTextureFiltering = `${ERenderTextureFiltering}`;

/** Part of a viewport's scene that samples a texture. */
export enum ERenderTextureGroup {
  /** Static surfaces: the level's geometry and the objects on it. */
  SURFACES = "surfaces",
  /** Grass only, and none of the surfaces. */
  GRASS = "grass",
}

/** Every `ERenderTextureGroup` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTextureGroup = `${ERenderTextureGroup}`;

/**
 * Texture quality: the most texels a texture keeps on its longer side.
 *
 * A larger texture is loaded from the first of its own mips that fits. One spread over a whole level, such as a
 * lightmap, or packing many pictures, such as a sprite sheet, is always kept whole.
 */
export enum ERenderTextureQuality {
  /** At most 512 texels a side. */
  LOW = "low",
  /** At most 1024 texels a side. */
  MEDIUM = "medium",
  /** At most 2048 texels a side. */
  HIGH = "high",
  /** Textures as they are stored. */
  FULL = "full",
}

/** Every `ERenderTextureQuality` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTextureQuality = `${ERenderTextureQuality}`;

/** State of a texture that a viewport's scene samples. */
export type RenderTextureReport = {
  reference: string;
  state: RenderTextureState;
  /** Part of the scene that samples the texture. */
  group: RenderTextureGroup;
};

/** Every `kind` the `RenderTextureState` union is told apart by, so a switch or a comparison names one. */
export enum ERenderTextureState {
  LOADING = "loading",
  /** Not read until something needs it, such as a terrain's heights while parallax is off. */
  NOT_RESIDENT = "notResident",
  LOADED = "loaded",
  /** The reference resolved to no file. */
  MISSING = "missing",
  /** The file could not be read or uploaded. */
  FAILED = "failed",
}

/** Load state of a texture that a viewport's scene samples. */
export type RenderTextureState =
  | { kind: "loading" }
  /** Not read until something needs it, such as a terrain's heights while parallax is off. */
  | { kind: "notResident" }
  | {
      kind: "loaded";
      width: number;
      height: number;
      levels: number;
      /** Pixel layout of the file, as the textures explorer names it. */
      layout: string;
      /** Whether it was expanded to 8 bits a channel instead of uploaded as stored. */
      isExpanded: boolean;
    }
  /** The reference resolved to no file. */
  | { kind: "missing" }
  /** The file could not be read or uploaded. */
  | { kind: "failed"; reason: string };

/**
 * Cores that the renderer's frame threads may run on: the render thread and the pool that records encode groups.
 *
 * These threads share a frame's trackers and reference counts, which cost most when their cache lines move between
 * caches.
 */
export enum ERenderThreadAffinity {
  /**
   * The fastest cores that share one last-level cache, such as one CCD of a Ryzen or the performance cores of a hybrid
   * Intel. Every core is used when all are alike and share one cache, or when those cores are too few to record a
   * frame.
   */
  AUTO = "auto",
  /** Every core. */
  OFF = "off",
}

/** Every `ERenderThreadAffinity` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderThreadAffinity = `${ERenderThreadAffinity}`;

/** Point of the frame at which it is tonemapped. */
export enum ERenderTonemapMode {
  /**
   * X-Ray's order: the lit scene is tonemapped once it is combined, and later passes draw colours that are already
   * tonemapped.
   */
  COMBINE = "combine",
  /**
   * Late tonemapping: the scene stays linear light through every pass, as upscalers expect, and is tonemapped once at
   * the viewport's size.
   */
  OUTPUT = "output",
}

/** Every `ERenderTonemapMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTonemapMode = `${ERenderTonemapMode}`;

/** Resolution of a trace: half the frame's width and height, one ray for four pixels, or full. */
export enum ERenderTraceSize {
  /** Half the frame's width and height, one ray for four pixels. */
  HALF = "half",
  /** The frame's full width and height. */
  FULL = "full",
}

/** Every `ERenderTraceSize` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderTraceSize = `${ERenderTraceSize}`;

/** Drawing size of the scene, its upscaling to the viewport, and the DLSS models. */
export type RenderUpscalingSettings = {
  /**
   * Size the scene is drawn at before it is upscaled, from the viewport's own down to a third of each side. TAA, FSR
   * and DLSS upscale over several frames; the other antialiasing modes use FSR 1.
   */
  scale: RenderScale;
  /** RCAS sharpening of an upscaled or temporally resolved frame, from 0 for none to 1 for the most. */
  sharpening: number | null;
  /** DLSS super resolution model. */
  dlssPreset: RenderDlssPreset;
  /**
   * Whether DLSS ray reconstruction replaces super resolution, denoising and upscaling the frame in one network.
   *
   * It needs a GPU that supports it and a scene in linear light, from linear lighting or the late tonemap.
   */
  isRayReconstructed: boolean;
  /** DLSS ray reconstruction model. */
  rayReconstructionPreset: RenderRayReconstructionPreset;
};

/** Settings of every renderer feature for one view, one struct a feature. */
export type RenderViewFeatures = {
  exposure: RenderExposureSettings;
  /** Point of the frame at which it is tonemapped. */
  tonemap: RenderTonemapMode;
  /** Space the light is computed in, either display-encoded values as in X-Ray or linear light. */
  colorSpace: RenderColorSpace;
  /** Brightness of linear lighting's sources relative to each other and to daylight. */
  lightLevel: RenderLightLevel;
  /**
   * Share of the weather's sun colour in the sun's hue at the physical light level: 0 uses the atmosphere's alone, 1
   * the weather's.
   */
  sunTint: number | null;
  /** Transform that brings linear lighting's frame to the display. */
  displayTransform: RenderDisplayTransform;
  /** Grading of linear lighting's frame before its display transform. */
  grading: RenderGradingSettings;
  /** Engine bloom; a tuning value set by the level's look. */
  bloom: RenderBloomSettings;
  /** Bloom method, and the settings of the mip-chain bloom. */
  mipChainBloom: RenderMipChainBloomSettings;
  /** Fog beyond the weather's keys: the engine's distance fog, or height fog. */
  fog: RenderFogSettings;
  /** Smoothing of the sky's colour bands. */
  debanding: RenderDebandingSettings;
  shadows: RenderShadowSettings;
  ambientOcclusion: RenderAmbientOcclusionSettings;
  /** Light that surfaces bounce onto each other, searched as the ambient occlusion settings say. */
  indirectLight: RenderIndirectLightSettings;
  /** Reflections of glossy surfaces and of refractive water. */
  reflections: RenderReflectionSettings;
  /** Falling rain, wet surfaces and puddles. */
  rain: RenderRainSettings;
  lights: RenderLightsSettings;
  water: RenderWaterSettings;
  /** Glass: the engine's, or physically based. */
  glass: RenderGlassSettings;
  grass: RenderGrassSettings;
  /** Lowest density of the sun's shafts; a tuning value set by the weather. */
  sunShafts: RenderSunShafts;
  /** Light scattered by the air in a froxel volume, or none. */
  volumetric: RenderVolumetricSettings;
  /** Level of detail of the static geometry. */
  lod: RenderLodSettings;
  /** Edge smoothing of the finished frame. */
  antialiasing: RenderAntialiasing;
  /** Parallax of the level's surfaces. */
  parallax: RenderParallaxSettings;
  /** Tiling of the terrain's detail textures. */
  terrain: RenderTerrainSettings;
  /** Camera effects on the resolved frame: motion blur, depth of field, vignette, grain and chromatic aberration. */
  camera: RenderCameraSettings;
  /** Corrections of the finished frame; a tuning value set by the level's look. */
  corrections: RenderImageCorrections;
  /** Console multipliers of the sun, the hemisphere and the ambient; a tuning value set by the level's look. */
  lightScales: RenderLightScales;
  /** Strength at which the baked hemisphere darkens the ambient, 0 for none; a tuning value of the view itself. */
  hemiStrength: number | null;
  /** Whether surfaces hidden behind the last frame's depth are skipped. */
  isOcclusionCulled: boolean;
  /**
   * Whether the depth of opaque surfaces is drawn first, so the G-buffer shades each pixel once. It costs a little
   * where few surfaces overlap, such as open ground seen from above.
   */
  isDepthPrepassed: boolean;
};

/** Shading of a view: lighting, wireframe, surface colours, normal maps and debug views. */
export type RenderViewMode = {
  /** Whether the scene is lit; when off its raw albedo shows. */
  isLit: boolean;
  /** Whether static surfaces are drawn as the edges of their triangles. */
  isWireframe: boolean;
  /** Source of the surfaces' albedo colour: textures, clay or a tint of their shader. */
  surfaceColor: RenderSurfaceColor;
  /** Whether bump textures change the surfaces' normals. */
  isNormalMapped: boolean;
  /** Picture the viewport shows: the finished frame, or a debug view. */
  debugView: RenderDebugView;
  /** Whether a spot meter reads the light at the view's centre into the frame reports. */
  isMetered: boolean;
};

/** Options one viewport draws its scene with; the playback of the world itself is the world's own. */
export type RenderViewOptions = {
  show: RenderShowFlags;
  mode: RenderViewMode;
  features: RenderViewFeatures;
  output: RenderViewOutput;
  asset: RenderAssetPreview;
  helpers: RenderHelperOptions;
};

/** Resolution of a view's frame and its upscaling. */
export type RenderViewOutput = {
  /**
   * Drawing size as a share of the output, and the upscaling to it. It is the only setting here; the output size
   * belongs to the view.
   */
  upscaling: RenderUpscalingSettings;
  /**
   * Height the frame is resolved at in device pixels, with the width following the viewport's shape.
   *
   * `None` uses the viewport's size times `output_scale`.
   */
  outputHeight: number | null;
  /** Share of the viewport's width and height the frame is resolved at when `output_height` is `None`. */
  outputScale: number | null;
};

/** Every `kind` the `RenderViewportEvent` union is told apart by, so a switch or a comparison names one. */
export enum ERenderViewportEvent {
  /** Cost of the recent frames. */
  FRAME = "frame",
  /** Settings its frames are drawn with after the renderer resolved the requested ones, sent on every change. */
  APPLIED = "applied",
  /** Loading progress of its scene, sent on every change. */
  LOAD = "load",
  /** Progress of its view towards showing the latest camera cut, sent on every change. */
  SETTLE = "settle",
  /** Reason the renderer cannot draw this viewport, sent once until it recovers. */
  FAILURE = "failure",
  /** Recovery after a failure. */
  RECOVERY = "recovery",
}

/** Event the renderer sends to a viewport's page. */
export type RenderViewportEvent =
  /** Cost of the recent frames. */
  | { kind: "frame"; report: RenderFrameReport }
  /** Settings its frames are drawn with after the renderer resolved the requested ones, sent on every change. */
  | { kind: "applied"; report: RenderAppliedReport }
  /** Loading progress of its scene, sent on every change. */
  | { kind: "load"; report: RenderLoadReport }
  /** Progress of its view towards showing the latest camera cut, sent on every change. */
  | { kind: "settle"; report: RenderSettleReport }
  /** Reason the renderer cannot draw this viewport, sent once until it recovers. */
  | { kind: "failure"; message: string }
  /** Recovery after a failure. */
  | { kind: "recovery" };

/** Number of a viewport, given by the renderer when it is attached. */
export type RenderViewportId = number;

/**
 * Long job of a viewport: a recording, a sequence, or a map or object capture; one runs at a time across all
 * viewports.
 */
export enum ERenderViewportJob {
  RECORDING = "recording",
  SEQUENCE = "sequence",
  CAPTURE = "capture",
}

/** Every `ERenderViewportJob` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderViewportJob = `${ERenderViewportJob}`;

/** Place of a viewport in its window and the page's background around it. */
export type RenderViewportLayout = {
  /** Rectangle of the viewport element, in device pixels of the window's client area. */
  rect: RenderRect;
  /** Device pixels for each CSS pixel; input coordinates are in CSS pixels. */
  scale: number | null;
  /** Page background painted under the viewports, seen around them and where one lags behind a layout change. */
  backdrop: RenderPageBackdrop;
};

/** Rendering method of light scattered by the air. */
export enum ERenderVolumetricMode {
  /** No light scattered by the air. */
  OFF = "off",
  /**
   * A grid along the view (froxels) in which the sun and the lamps with shafts scatter, shadowed and accumulated over
   * frames.
   */
  FROXELS = "froxels",
}

/** Every `ERenderVolumetricMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderVolumetricMode = `${ERenderVolumetricMode}`;

/** Rendering method of scattered light and the settings of the froxel volume. */
export type RenderVolumetricSettings = {
  /** Light scattered by the air, either none or a volume that the sun and the lamps with shafts scatter in. */
  mode: RenderVolumetricMode;
  /** Scattering strength of the froxel volume; 1 is the designed strength. */
  intensity: number | null;
  /** Preference for scattering forwards: 0 scatters evenly in all directions, 0.9 almost only ahead. */
  anisotropy: number | null;
  /** Depth of the froxel volume along the view, in metres. */
  distance: number | null;
};

/** Rendering method of water. */
export enum ERenderWaterMode {
  /** X-Ray's water, which reflects the sky over its base texture (`water.ps`, `waterd.ps`). */
  SKY_REFLECTION = "skyReflection",
  /** Water that refracts what lies under it, clouds with depth, reflects the scene and has soft edges. */
  REFRACTIVE = "refractive",
}

/** Every `ERenderWaterMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type RenderWaterMode = `${ERenderWaterMode}`;

/**
 * Settings of water (`water.vs`, `water.ps`, `waterd.ps`).
 *
 * The defaults are the engine's constants from `shared/waterconfig.h` and `def_distort`, with the wave height of 1/60
 * rounded to the setting's step.
 */
export type RenderWaterSettings = {
  /** Whether water is drawn; when off, what lies under it shows. */
  isEnabled: boolean;
  /**
   * Rendering method of water, either X-Ray's, which reflects the sky, or refractive water, which has settings of its
   * own.
   */
  mode: RenderWaterMode;
  /** Whether the water fades and darkens with the depth behind it and lays foam in the shallows (`r2_soft_water`). */
  isSoft: boolean;
  /** Whether water distorts what is seen through it. */
  isDistorted: boolean;
  /**
   * Wave height of X-Ray's water, in metres (`W_POSITION_SHIFT_HEIGHT`).
   *
   * Refractive water has a flat surface and waves in its textures only.
   */
  waveHeight: number | null;
  /** Speed of the waves of X-Ray's water (`W_POSITION_SHIFT_SPEED`). */
  waveSpeed: number | null;
  /** Scroll speed of the two normal layers; 1 is X-Ray's. */
  ripple: number | null;
  /** Strength of the sky's reflection; 1 is X-Ray's. */
  reflection: number | null;
  /** Largest shift of what is seen through distorting water and particles, as a share of the screen (`def_distort`). */
  distortion: number | null;
  refractive: RenderRefractiveWaterSettings;
};
