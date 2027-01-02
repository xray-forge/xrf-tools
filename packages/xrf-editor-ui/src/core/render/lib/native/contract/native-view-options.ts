import {
  ERenderBloomMode,
  ERenderDebugView,
  ERenderParallaxMode,
  ERenderSurfaceColor,
  RenderHelperOptions,
  RenderShowFlags,
  RenderViewFeatures,
  RenderViewMode,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldSoundToggles, WorldToggles } from "@xrf/ipc/types/xrf-world";

import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { NATIVE_RENDER_OUTPUT, TRenderOutput } from "@/core/render/lib/settings/device/render-resolution";
import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/**
 * Shading a view chooses, apart from the features every viewport shares.
 */
export type TNativeViewShading = TSettled<
  Pick<RenderViewMode, "debugView" | "isNormalMapped" | "isLit" | "isMetered" | "isWireframe" | "surfaceColor"> &
    Pick<RenderViewFeatures, "skyVisibilityStrength">
>;

/**
 * Parts of a scene a view draws: the sky and its weather, grass, water, wall marks and particles, and the lowest
 * density of the sun shafts.
 *
 * {@link toNativeWorldToggles} sets what plays in the world.
 */
export interface INativeViewSwitches
  extends
    Pick<
      RenderShowFlags,
      | "isCalibrationVisible"
      | "isClouded"
      | "isFogged"
      | "isLensFlared"
      | "isParticled"
      | "isSkyHazed"
      | "isSkyVisible"
      | "isSunShafted"
      | "isWallmarked"
    >,
    Pick<RenderViewFeatures, "sunShafts"> {
  /** Whether the view draws the grass that the features enable. */
  isGrassy: boolean;
  /** Whether the view draws the parallax that the features enable. */
  isParallaxed: boolean;
  /** Whether the view draws the water that the features enable. */
  isWaterVisible: boolean;
}

/**
 * Exposure, light scales, bloom and corrections of a scene, on top of its weather.
 */
export type TNativeConsoleProfile = TSettled<
  Pick<RenderViewFeatures, "bloom" | "corrections" | "exposure" | "lightScales">
>;

/**
 * Switches of an asset viewer's scene: everything off but the wall marks.
 */
const NO_NATIVE_VIEW_SWITCHES: INativeViewSwitches = {
  isCalibrationVisible: false,
  isClouded: false,
  isFogged: false,
  isGrassy: false,
  isLensFlared: false,
  isParallaxed: false,
  isParticled: false,
  isSkyHazed: false,
  isSkyVisible: false,
  isSunShafted: false,
  isWallmarked: true,
  isWaterVisible: false,
  sunShafts: { minimum: 0 },
};

/**
 * No helpers drawn: for a viewer without level objects, and the initial state of a level viewer.
 */
export const NO_NATIVE_HELPERS: RenderHelperOptions = {
  distanceScale: 1,
  hidden: [],
  hovered: null,
  isRestFaded: false,
  isShown: false,
  kinds: 0,
  occludedStrength: 0.25,
  selected: [],
};

/**
 * Profile without scaling, bloom or corrections, for an asset viewer.
 */
const NEUTRAL_NATIVE_CONSOLE_PROFILE: Omit<TNativeConsoleProfile, "exposure"> = {
  bloom: { isEnabled: false, radius: 3, strength: 0.7, threshold: 0.00001 },
  corrections: { exposure: 1, gamma: 1, grading: [0, 0, 0], saturation: 1 },
  lightScales: { ambient: 1, skyLight: 1, sun: 1 },
};

/**
 * Builds the options a native viewport draws a level with.
 *
 * An asset viewer sets its light and backdrop on top. {@link toNativeWorldToggles} sets what plays in the world.
 *
 * @param shading - Shading of the view.
 * @param features - Shared features, as the view narrows them.
 * @param switches - Parts of the scene the view draws.
 * @param consoleProfile - Exposure, light scales, bloom and corrections.
 * @param output - Size the frame is resolved at, the viewport's own by default.
 */
export function toNativeViewOptions(
  shading: TNativeViewShading,
  features: IRenderFeatureSettings,
  switches: INativeViewSwitches,
  consoleProfile: TNativeConsoleProfile,
  output: TRenderOutput = NATIVE_RENDER_OUTPUT
): RenderViewOptions {
  const { grass, shadows, water } = features;
  const { corrections } = consoleProfile;

  return {
    asset: { backdrop: null, backdropCheckerboard: null, checker: 0, lighting: null, object: null, plainColor: null },
    helpers: NO_NATIVE_HELPERS,
    features: {
      ambientOcclusion: features.ambientOcclusion,
      antialiasing: features.antialiasing,
      bloom: consoleProfile.bloom,
      camera: features.camera,
      colorSpace: features.colorSpace,
      corrections: { ...corrections, grading: [...corrections.grading] },
      debanding: features.debanding,
      displayTransform: features.displayTransform,
      lightLevel: features.lightLevel,
      sunTint: features.sunTint,
      mipChainBloom: features.mipChainBloom,
      grading: features.grading,
      exposure: consoleProfile.exposure,
      fog: features.fog,
      glass: features.glass,
      grass: { ...grass, isEnabled: grass.isEnabled && switches.isGrassy },
      skyVisibilityStrength: shading.skyVisibilityStrength,
      indirectLight: features.indirectLight,
      isDepthPrepassed: features.isDepthPrepassed,
      isOcclusionCulled: features.isOcclusionCulled,
      lightScales: consoleProfile.lightScales,
      lights: features.lights,
      rain: features.rain,
      reflections: features.reflections,
      lod: features.lod,
      // The switch turns off both the engine's steep parallax and the occlusion march.
      parallax: switches.isParallaxed
        ? features.parallax
        : { ...features.parallax, isSteep: false, mode: ERenderParallaxMode.STEEP },
      shadows: { ...shadows, cascades: [...shadows.cascades], swayRates: [...shadows.swayRates] },
      sunShafts: { ...switches.sunShafts },
      terrain: features.terrain,
      tonemap: features.tonemap,
      volumetric: features.volumetric,
      water: { ...water, isEnabled: water.isEnabled && switches.isWaterVisible },
    },
    mode: {
      debugView: shading.debugView,
      isNormalMapped: shading.isNormalMapped,
      isLit: shading.isLit,
      isMetered: shading.isMetered,
      isWireframe: shading.isWireframe,
      surfaceColor: shading.surfaceColor,
    },
    output: { ...output, upscaling: features.upscaling },
    show: {
      isAlphaVisible: true,
      isCalibrationVisible: switches.isCalibrationVisible,
      isClouded: switches.isClouded,
      isFogged: switches.isFogged,
      isGridVisible: true,
      isLensFlared: switches.isLensFlared,
      isParticled: switches.isParticled,
      isSkyHazed: switches.isSkyHazed,
      isSkyVisible: switches.isSkyVisible,
      isSunShafted: switches.isSunShafted,
      isWallmarked: switches.isWallmarked,
    },
  };
}

/**
 * Builds the toggles of what plays and sounds in a view's world.
 *
 * @param switches - Parts of the world that play.
 * @param hiddenSpawnObjects - Indices of the spawned objects hidden one by one, ascending.
 * @param sound - Sounds heard while the view listens, all by default.
 */
export function toNativeWorldToggles(
  switches: Omit<WorldToggles, "hiddenSpawnObjects" | "sound">,
  hiddenSpawnObjects: Array<number> = [],
  sound: WorldSoundToggles = NATIVE_WORLD_SOUND_TOGGLES
): WorldToggles {
  return {
    hiddenSpawnObjects,
    isAmbientEffectPlayed: switches.isAmbientEffectPlayed,
    isCampfireLit: switches.isCampfireLit,
    isRainy: switches.isRainy,
    isSpawnedDetectorHidden: switches.isSpawnedDetectorHidden,
    isSpawnedItems: switches.isSpawnedItems,
    isSpawnedLamps: switches.isSpawnedLamps,
    isSpawnedProps: switches.isSpawnedProps,
    isSpawnedReleased: switches.isSpawnedReleased,
    isSpawnedWeapons: switches.isSpawnedWeapons,
    isThundering: switches.isThundering,
    isWindy: switches.isWindy,
    sound: { ...sound },
  };
}

/**
 * Toggles with every category of sound heard.
 */
export const NATIVE_WORLD_SOUND_TOGGLES: WorldSoundToggles = {
  isAmbience: true,
  isHeard: true,
  isMusic: true,
  isWorld: true,
};

/**
 * Builds the options a native viewport draws one asset with: textured, without sky or weather.
 *
 * The light has the engine's noon scale and the exposure is held, since one asset gives it no scene to adapt to. The
 * viewer adds its light and backdrop.
 *
 * @param shading - Shading chosen in the viewer's toolbar.
 * @param features - Features every viewport shares.
 * @param output - Size the frame is resolved at, the viewport's own by default.
 */
export function toNativeAssetViewOptions(
  shading: Pick<TNativeViewShading, "isNormalMapped" | "isLit" | "isWireframe">,
  features: IRenderFeatureSettings,
  output: TRenderOutput = NATIVE_RENDER_OUTPUT
): RenderViewOptions {
  return toNativeViewOptions(
    {
      ...shading,
      debugView: ERenderDebugView.FINAL,
      skyVisibilityStrength: 1,
      isMetered: false,
      surfaceColor: ERenderSurfaceColor.TEXTURED,
    },
    // One asset has no bloom: the profile turns the engine's off, and this the mip chain's.
    { ...features, mipChainBloom: { ...features.mipChainBloom, mode: ERenderBloomMode.SEPARABLE } },
    NO_NATIVE_VIEW_SWITCHES,
    { ...NEUTRAL_NATIVE_CONSOLE_PROFILE, exposure: { ...features.exposure, isEnabled: false } },
    output
  );
}
