import { DEFAULT_LEVEL_SURFACE_OPTIONS, ILevelSurfaceOptions } from "@/core/level/lib/surface/level-surface-options";

/**
 * Toggles of a level view.
 */
export interface ILevelViewOptions extends ILevelSurfaceOptions {
  /** Whether the ground grid and the level's extent are drawn. */
  isGridVisible: boolean;
  /** Whether the axis marker is drawn at the level's origin. */
  isAxesVisible: boolean;
  /** Whether a marker shows the direction of the level's directional light; it is separate from the sky's sun. */
  isSunMarked: boolean;
  /** Whether the frame cost and camera readouts are shown. */
  isStatsVisible: boolean;
  /** Whether the frame readout shows the light at the viewport's centre, in stops around middle grey. */
  isMetered: boolean;
  /**
   * Whether calibration props are drawn: a grey sphere, a white sphere, a mirror ball and a colour chart.
   *
   * They stand ahead of the camera's position at the time they were turned on, lit as the level's surfaces are.
   */
  isCalibrationVisible: boolean;
  /** Whether the weather's fog is drawn. */
  isFogged: boolean;
  /** Whether the sky cube is drawn instead of the plain backdrop. */
  isSkyVisible: boolean;
  /**
   * Whether the distance fades into the sky's own colour at the horizon.
   *
   * Otherwise it fades as in the engine: to the flat fog colour, then into the sky by the square of the fog, which
   * leaves a band where the fog is darker than the horizon.
   */
  isSkyHazed: boolean;
  /** Whether clouds are drawn over the sky. */
  isClouded: boolean;
  /** Whether the sun's lens flares are drawn, as with the game's `disable_lens_flare 0`. */
  isLensFlared: boolean;
  /** Whether the sun's light shafts are drawn, as the game's `r2_sun_shafts` does at its highest quality. */
  isSunShafted: boolean;
  /** Whether the weather's rain is drawn. */
  isRainy: boolean;
  /** Whether the weather's lightning strikes. */
  isThundering: boolean;
  /** Whether distant clumps of trees are drawn as impostors, as in the game. */
  isImpostors: boolean;
  /** Whether the sun casts shadows, while the settings enable them. */
  isShadowed: boolean;
  /** Whether ambient occlusion is applied, while the settings enable it. */
  isOccluded: boolean;
  /** Whether hidden static draws are culled, while the settings enable it. */
  isOcclusionCulled: boolean;
  /** Whether opaque depth is drawn before shading, while the settings enable it. */
  isDepthPrepassed: boolean;
  /** Whether edges are antialiased, while the settings enable it. */
  isAntialiased: boolean;
  /** Whether trees and grass sway in the wind. */
  isWindy: boolean;
  /** Whether grass is drawn, while the settings enable it. */
  isGrassy: boolean;
  /** Whether surfaces use parallax, while the settings enable it. */
  isParallaxed: boolean;
  /** Whether spawned lights are lit, while the settings enable them. */
  isLightsVisible: boolean;
  /** Whether water is drawn, while the settings enable it. */
  isWaterVisible: boolean;
  /** Whether particle systems of the level and its zones play. */
  isParticled: boolean;
  /** Whether campfires burn, as the engine starts them; otherwise they smoulder. */
  isCampfireLit: boolean;
  /** Whether the weather's ambient effects play near the camera, with their wind. */
  isAmbientEffectPlayed: boolean;
  /** Whether spawned physics objects, breakables, boxes and vehicles are drawn. */
  isSpawnedProps: boolean;
  /** Whether spawned items other than weapons are drawn. */
  isSpawnedItems: boolean;
  /** Whether spawned firearms and grenades are drawn. */
  isSpawnedWeapons: boolean;
  /** Whether the models of spawned hanging lamps are drawn; it does not affect their light. */
  isSpawnedLamps: boolean;
  /** Whether objects that a new game releases are drawn, each with its group. */
  isSpawnedReleased: boolean;
  /**
   * Whether artefacts that only a detector reveals are drawn and lit; otherwise they are hidden, as in the game.
   */
  isSpawnedDetectorHidden: boolean;
  /** Whether the level is heard while its viewport is active; its schedules keep running while it is off. */
  isSoundHeard: boolean;
  /** Whether the level's music is heard. */
  isMusicHeard: boolean;
  /** Whether static sounds and the weather's channels, rain, thunder and ambient effects are heard. */
  isAmbienceHeard: boolean;
  /** Whether sounds of anomalies and campfires are heard. */
  isWorldHeard: boolean;
}

/**
 * Full strength of the baked hemisphere occlusion, as the engine applies it.
 */
export const DEFAULT_LEVEL_HEMI_STRENGTH: number = 1;

export const DEFAULT_LEVEL_VIEW_OPTIONS: ILevelViewOptions = {
  ...DEFAULT_LEVEL_SURFACE_OPTIONS,
  isAmbienceHeard: true,
  isAmbientEffectPlayed: true,
  isAntialiased: true,
  isAxesVisible: false,
  isCalibrationVisible: false,
  isCampfireLit: true,
  isClouded: true,
  isDepthPrepassed: true,
  isFogged: true,
  isGrassy: true,
  isGridVisible: false,
  isImpostors: true,
  isLightsVisible: true,
  isLensFlared: true,
  isMetered: false,
  isMusicHeard: true,
  isOccluded: true,
  isOcclusionCulled: true,
  isParallaxed: true,
  isParticled: true,
  isRainy: true,
  isShadowed: true,
  isSkyHazed: true,
  isSkyVisible: true,
  isSoundHeard: true,
  isSpawnedDetectorHidden: true,
  isSpawnedItems: true,
  isSpawnedLamps: true,
  isSpawnedProps: true,
  isSpawnedReleased: false,
  isSpawnedWeapons: true,
  isWindy: true,
  isWorldHeard: true,
  isStatsVisible: true,
  isSunMarked: false,
  isSunShafted: true,
  isThundering: true,
  isWaterVisible: true,
};
