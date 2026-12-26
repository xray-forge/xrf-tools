import { RenderTextureReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldLevelFindings, WorldSurfaceGeometry } from "@xrf/ipc/types/xrf-world";

import { ILevelSurfaceGeometry, toLevelSurfaceGeometry } from "@/core/level/lib/surface/level-surface-geometry";
import {
  EMPTY_LEVEL_TEXTURE_REPORT,
  ILevelTextureReport,
  toLevelTextureReport,
} from "@/core/level/lib/texture/level-texture-report";

/**
 * Renderer data about the open level, available once the level is fully resident.
 */
export interface ILevelResident {
  /** Geometry drawn by each shader table entry, keyed by shader id. */
  surfaces: ReadonlyMap<number, ILevelSurfaceGeometry>;
  /** State of the level's textures. */
  textures: ILevelTextureReport;
  /** Parts of the level the renderer could not draw as requested. */
  findings: WorldLevelFindings;
}

/**
 * Data of a level that is not resident yet.
 */
export const EMPTY_LEVEL_RESIDENT: ILevelResident = {
  findings: { models: [], sectors: [], skipped: [] },
  surfaces: new Map(),
  textures: EMPTY_LEVEL_TEXTURE_REPORT,
};

/**
 * Converts renderer reports to the form the level's panels read.
 *
 * @param measured - Geometry of each shader table entry.
 * @param textures - State of each texture the level samples.
 * @param findings - Parts the renderer could not draw as requested.
 * @returns The resident data.
 */
export function toLevelResident(
  measured: Array<WorldSurfaceGeometry>,
  textures: Array<RenderTextureReport>,
  findings: WorldLevelFindings
): ILevelResident {
  return { findings, surfaces: toLevelSurfaceGeometry(measured), textures: toLevelTextureReport(textures) };
}
