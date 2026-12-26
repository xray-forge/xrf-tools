/**
 * Camera planes and overlay look of a level viewport.
 */
export interface ILevelRenderConfig {
  /** Near plane in metres, `VIEWPORT_NEAR` of `xrEngine/device.h`. */
  cameraNear: number;
  /** Far plane in metres; fog can bring it closer. */
  cameraFar: number;
  /** Colour of ordinary grid lines. */
  gridColor: number;
  /** Colour of the two grid lines that cross at the origin. */
  gridOriginColor: number;
  /** Approximate number of grid cells across the level; the step is rounded to a readable number. */
  gridCells: number;
  /** Number of parts each grid cell is split into. */
  gridSubdivision: number;
  /** Colour of the grid and box around the level's extent. */
  boundsColor: number;
  /** Colour of the sun marker. */
  sunColor: number;
  /** Width of the sun marker, in CSS pixels. */
  sunSize: number;
}

export const DEFAULT_LEVEL_RENDER_CONFIG: ILevelRenderConfig = {
  boundsColor: 0xffb300,
  cameraFar: 5000,
  cameraNear: 0.2,
  gridCells: 40,
  gridSubdivision: 2,
  gridColor: 0x3a4148,
  gridOriginColor: 0x7a8894,
  sunColor: 0xfff2c8,
  sunSize: 24,
};
