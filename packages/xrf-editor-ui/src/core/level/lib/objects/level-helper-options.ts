import { LEVEL_OBJECT_KINDS, LevelObjectKind, LevelObjectKindEntry } from "@xrf/ipc/types/xrf-level-presentation";
import { clamp } from "@xrf/math";
import { isRecord } from "@xrf/types";

import { getLevelObjectKind } from "@/core/level/lib/objects/level-object-kinds";
import { IRenderLimits } from "@/core/render/lib/features/render-limits";

/**
 * Stored options of the helpers drawn over level objects.
 */
export interface ILevelHelperOptions {
  /** Whether helpers are drawn at all; each kind keeps its own choice while they are off. */
  isShown: boolean;
  /** Helper switch of each kind; a missing kind uses the default of the kind table. */
  kinds: Partial<Record<LevelObjectKind, boolean>>;
  /** Whether static and zone sounds draw spheres at their minimum and maximum distance, with playing ones lit. */
  isEmitterShown: boolean;
  /** Opacity of a wire hidden behind the level, from 0 to 1. */
  occludedStrength: number;
  /** Scale of every kind's draw distance. */
  distanceScale: number;
  /** Whether everything without a helper or selection is dimmed and greyed ("Fade the rest"). */
  isRestFaded: boolean;
  /** Whether visible helpers are also drawn into screenshots ("Include in screenshots"). */
  isScreenshotHelped: boolean;
}

/**
 * Change of the helper switches of several kinds.
 */
export interface ILevelHelperKindsChange {
  kinds: ReadonlyArray<LevelObjectKind>;
  isOn: boolean;
}

/**
 * Reason shown on helper switches that are disabled while helpers are off.
 */
export const LEVEL_HELPERS_OFF_REASON: string = "Helpers are off: turn them on with G";

/**
 * Range and step of the occluded wire opacity.
 */
export const LEVEL_HELPER_OCCLUDED_LIMITS: IRenderLimits = { max: 1, min: 0, step: 0.05 };

/**
 * Range and step of the draw distance scale.
 */
export const LEVEL_HELPER_DISTANCE_LIMITS: IRenderLimits = { max: 4, min: 0.25, step: 0.25 };

/**
 * Default helper options, with helpers off.
 */
export const DEFAULT_LEVEL_HELPER_OPTIONS: ILevelHelperOptions = {
  distanceScale: 1,
  isEmitterShown: false,
  isRestFaded: false,
  isScreenshotHelped: false,
  isShown: false,
  kinds: {},
  occludedStrength: 0.25,
};

/**
 * Returns whether a kind's helper is switched on, regardless of the main switch.
 */
export function isLevelHelperOn(options: ILevelHelperOptions, kind: LevelObjectKind): boolean {
  return options.kinds[kind] ?? getLevelObjectKind(kind).isHelpedByDefault;
}

/**
 * Returns a stored number within its limits, or the default when none was stored.
 */
function toLimited(stored: unknown, limits: IRenderLimits, fallback: number): number {
  return typeof stored === "number" && Number.isFinite(stored) ? clamp(stored, limits.min, limits.max) : fallback;
}

/**
 * Reads stored helper options.
 *
 * @param stored - Parsed stored value, or null when nothing was stored.
 * @returns The options, with defaults for missing values and without unknown kinds.
 */
export function toLevelHelperOptions(stored: unknown): ILevelHelperOptions {
  if (!isRecord(stored)) {
    return DEFAULT_LEVEL_HELPER_OPTIONS;
  }

  const kinds: Record<string, unknown> = isRecord(stored.kinds) ? stored.kinds : {};

  return {
    distanceScale: toLimited(
      stored.distanceScale,
      LEVEL_HELPER_DISTANCE_LIMITS,
      DEFAULT_LEVEL_HELPER_OPTIONS.distanceScale
    ),
    isEmitterShown:
      typeof stored.isEmitterShown === "boolean" ? stored.isEmitterShown : DEFAULT_LEVEL_HELPER_OPTIONS.isEmitterShown,
    isRestFaded:
      typeof stored.isRestFaded === "boolean" ? stored.isRestFaded : DEFAULT_LEVEL_HELPER_OPTIONS.isRestFaded,
    isScreenshotHelped:
      typeof stored.isScreenshotHelped === "boolean"
        ? stored.isScreenshotHelped
        : DEFAULT_LEVEL_HELPER_OPTIONS.isScreenshotHelped,
    isShown: typeof stored.isShown === "boolean" ? stored.isShown : DEFAULT_LEVEL_HELPER_OPTIONS.isShown,
    kinds: Object.fromEntries(
      LEVEL_OBJECT_KINDS.filter((entry: LevelObjectKindEntry) => typeof kinds[entry.kind] === "boolean").map(
        (entry: LevelObjectKindEntry) => [entry.kind, kinds[entry.kind]]
      )
    ),
    occludedStrength: toLimited(
      stored.occludedStrength,
      LEVEL_HELPER_OCCLUDED_LIMITS,
      DEFAULT_LEVEL_HELPER_OPTIONS.occludedStrength
    ),
  };
}
