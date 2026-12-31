// Auto-generated rust bindings. Do not edit it manually.

import { LevelMapArea } from "#/types/xrf-level-source";
import { TextureEncodingFormat, TextureEncodingQuality } from "#/types/xrf-texture";

/** Default longer side of a level map in pixels, the size of the shipped maps. */
export const LEVEL_MAP_DEFAULT_LONG_SIDE: number = 2048;

/** Default frames drawn at a tile before the one that is kept, which the temporal passes need to converge. */
export const LEVEL_MAP_DEFAULT_SETTLE_FRAMES: number = 16;

/** Supersampling factors of a level map, lowest first. */
export const LEVEL_MAP_SUPERSAMPLINGS: [number, number, number] = [1, 2, 4];

/** Weather cycle a level map is drawn in, as `CDemoRecord` does. Not every game has it. */
export const LEVEL_MAP_WEATHER_CYCLE = "map" as const;

/** DDS settings of a level map: its format, encoding quality and mipmaps. */
export type LevelMapDdsSettings = {
  format: TextureEncodingFormat;
  quality: TextureEncodingQuality;
  /** Whether the DDS has its whole mip chain, reduced with the X-Ray converter's Kaiser kernel. */
  isMipmapped: boolean;
};

/** Size and quality of a level map, worked out from its request. */
export type LevelMapPlan = {
  /** Map size in pixels, in the proportions of its area. */
  width: number;
  height: number;
  /** Metres of ground one pixel covers. */
  metresPerPixel: number | null;
  /** Tiles the renderer draws the map in. */
  tiles: number;
  /** Supersampling factor of a tile on each side. */
  supersampling: number;
};

/** Request for a level map: the area and heights drawn, and the size and quality to draw them at. */
export type LevelMapRequest = {
  /** Area of the map, in engine space. */
  area: LevelMapArea;
  /** Lowest and highest height that is drawn, in metres. */
  bottom: number | null;
  top: number | null;
  /** Pixels of the longer side; the shorter follows the area's proportions. */
  longSide: number;
  /** Supersampling factor of a tile on each side; absent for the default of the size. */
  supersampling: number | null;
  /** Frames drawn at each tile before the one that is kept. */
  settleFrames: number;
  /** Whether grass is drawn; the engine's own map has none. */
  isGrassed: boolean;
};
