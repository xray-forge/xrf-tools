import { MapPlanOutcome } from "@xrf/ipc/types/xrf-editor-levels";
import {
  LEVEL_MAP_DEFAULT_LONG_SIDE,
  LEVEL_MAP_DEFAULT_SETTLE_FRAMES,
  LevelMapRequest,
} from "@xrf/ipc/types/xrf-level-map-renderer";
import { LevelMapDescription } from "@xrf/ipc/types/xrf-level-source";
import { RENDER_MAP_MOST_PIXELS } from "@xrf/ipc/types/xrf-renderer-contract";
import { VisualBounds } from "@xrf/ipc/types/xrf-visual";
import { IPoint3 } from "@xrf/math";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Source of a level map's area.
 */
export enum ELevelMapArea {
  /** `[level_map] bound_rect` of the level's `level.ltx`, where the PDA places its map. */
  LEVEL_MAP = "level-map",
  /** Box around every sector of the level, the fallback of `CDemoRecord`. */
  LEVEL_GEOMETRY = "level-geometry",
  /** Four numbers typed in or taken from the current view. */
  CUSTOM = "custom",
}

/**
 * Weather and look of a level map. Spawned objects, water, shadows and grass have their own switches.
 */
export enum ELevelMapLook {
  /** `map` weather, as `CDemoRecord` uses. */
  MAP = "map",
  /** Weather, time and look of the view, without what a view from above cannot draw. */
  CURRENT_VIEW = "current-view",
}

/**
 * Area of a level map from above, in engine space: the minimum and maximum `x` and `z`.
 */
export interface ILevelMapRect {
  minX: number;
  minZ: number;
  maxX: number;
  maxZ: number;
}

/**
 * Parameters of a level map capture, as chosen in its dialog.
 */
export interface ILevelMapParameters {
  area: ELevelMapArea;
  rect: ILevelMapRect;
  /** Lowest and highest height that is drawn, in engine `y`. */
  bottom: number;
  top: number;
  /** Pixels of the map's longer side; the shorter one follows the area's proportions. */
  longSide: number;
  look: ELevelMapLook;
  /** Whether spawned objects, water and shadows are drawn. */
  isSpawned: boolean;
  isWatered: boolean;
  isShadowed: boolean;
  /** Whether grass is drawn; experimental, since the engine's map has none. */
  isGrassed: boolean;
  /** Supersampling factor of a tile on each side, or null for the default of the size. */
  supersampling: Nullable<number>;
  /** Frames drawn at each tile before the one that is kept. */
  settleFrames: number;
}

/**
 * Backend's plan of a level map, with the request it answers.
 */
export interface IPlannedLevelMap extends MapPlanOutcome {
  request: LevelMapRequest;
}

/**
 * Choices of a map's longer side, in pixels.
 */
export const LEVEL_MAP_LONG_SIDES: ReadonlyArray<number> = [1024, 2048, 4096, 8192, RENDER_MAP_MOST_PIXELS];

/**
 * Shortest side in metres of an area taken from the current view.
 */
export const LEVEL_MAP_VIEW_LEAST: number = 50;

/**
 * Returns the backend's request for a map's parameters.
 */
export function toLevelMapRequest(parameters: ILevelMapParameters): LevelMapRequest {
  const { rect, bottom, top, longSide, supersampling, settleFrames, isGrassed } = parameters;

  return { area: rect, bottom, top, longSide, supersampling, settleFrames, isGrassed };
}

/**
 * Box of a level from above, in engine space: its area and heights.
 */
export interface ILevelMapVolume {
  rect: ILevelMapRect;
  bottom: number;
  top: number;
}

/**
 * Returns the area of the level's own map.
 *
 * @param levelMap - Map placement in the level's `level.ltx`, or null for none.
 * @returns The area, or null without a map or when a coordinate is not a number.
 */
export function toLevelMapRect(levelMap: Nullable<LevelMapDescription>): Nullable<ILevelMapRect> {
  if (!levelMap) {
    return null;
  }

  const { minX, minZ, maxX, maxZ } = levelMap.area;

  if (minX === null || minZ === null || maxX === null || maxZ === null) {
    return null;
  }

  return { minX, minZ, maxX, maxZ };
}

/**
 * Converts a level's bounds from renderer to engine space, where `z` is negated.
 *
 * @param bounds - Box around every sector, in renderer space, or null for none.
 * @returns The box, or null without bounds or when a coordinate is not a number.
 */
export function toLevelMapVolume(bounds: Nullable<VisualBounds>): Nullable<ILevelMapVolume> {
  if (!bounds) {
    return null;
  }

  const { min, max } = bounds.boundingBox;

  if (min.x === null || min.y === null || min.z === null || max.x === null || max.y === null || max.z === null) {
    return null;
  }

  return {
    rect: { minX: min.x, minZ: -max.z, maxX: max.x, maxZ: -min.z },
    bottom: min.y,
    top: max.y,
  };
}

/**
 * Returns the area that a map from above frames around the camera.
 *
 * It is a square centred under the camera. Its side is twice the camera's height above the lowest ground, and at least
 * {@link LEVEL_MAP_VIEW_LEAST}.
 *
 * @param at - Camera position, in engine space.
 * @param bottom - Lowest height that is drawn.
 */
export function toLevelMapViewRect(at: IPoint3, bottom: number): ILevelMapRect {
  const half: number = Math.max(LEVEL_MAP_VIEW_LEAST / 2, at.y - bottom);

  return { minX: at.x - half, minZ: at.z - half, maxX: at.x + half, maxZ: at.z + half };
}

/**
 * Returns the area of a map from its source.
 *
 * @param area - Source of the area.
 * @param levelMap - Map placement in the level's `level.ltx`, or null for none.
 * @param volume - Box of the level.
 * @param current - Current area, which a custom source keeps.
 * @returns Area of the level's map, or of its box when it has none, or `current`.
 */
export function toLevelMapAreaRect(
  area: ELevelMapArea,
  levelMap: Nullable<ILevelMapRect>,
  volume: ILevelMapVolume,
  current: ILevelMapRect
): ILevelMapRect {
  switch (area) {
    case ELevelMapArea.LEVEL_MAP:
      return levelMap ?? volume.rect;
    case ELevelMapArea.LEVEL_GEOMETRY:
      return volume.rect;
    case ELevelMapArea.CUSTOM:
      return current;
    default:
      return assertExhaustive(area);
  }
}

/**
 * Returns the first parameters of the capture dialog.
 *
 * They cover the level's map, or its box when it has none, over the level's whole height, with the size of the shipped
 * maps and the engine's look.
 *
 * @param levelMap - Map placement in the level's `level.ltx`, or null for none.
 * @param volume - Box of the level.
 */
export function toDefaultLevelMapParameters(
  levelMap: Nullable<ILevelMapRect>,
  volume: ILevelMapVolume
): ILevelMapParameters {
  const area: ELevelMapArea = levelMap ? ELevelMapArea.LEVEL_MAP : ELevelMapArea.LEVEL_GEOMETRY;

  return {
    area,
    rect: toLevelMapAreaRect(area, levelMap, volume, volume.rect),
    bottom: volume.bottom,
    top: volume.top,
    longSide: LEVEL_MAP_DEFAULT_LONG_SIDE,
    look: ELevelMapLook.MAP,
    isSpawned: false,
    isWatered: true,
    isShadowed: true,
    isGrassed: false,
    supersampling: null,
    settleFrames: LEVEL_MAP_DEFAULT_SETTLE_FRAMES,
  };
}
