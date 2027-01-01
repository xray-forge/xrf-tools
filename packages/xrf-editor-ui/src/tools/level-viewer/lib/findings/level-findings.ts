import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldSectorSkip } from "@xrf/ipc/types/xrf-world";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { listTextureFindings } from "@/core/level/lib/findings/level-texture-findings";
import { ILevelSpawnReport } from "@/core/level/lib/spawn/level-spawn-report";
import { ILevelTextureFinding } from "@/core/level/lib/texture/level-texture-report";

import { listDrawableFindings } from "./level-drawable-findings";
import { listSpawnFindings } from "./level-spawn-findings";
import { listSurfaceFindings } from "./level-surface-findings";

/**
 * Sources of a level's problems.
 */
export interface ILevelFindingSources {
  /** Problems of the texture set, each a reference with a reason. */
  textures: ReadonlyArray<ILevelTextureFinding>;
  /** Resolved shader table of the level, in its order. */
  surfaces: ReadonlyArray<XraySurfaceDescriptor>;
  /** Drawables that the resident packs could not read. */
  skipped: ReadonlyArray<WorldSectorSkip>;
  /** Sectors that could not be read, by index. */
  sectors: ReadonlyArray<RenderLoadFailure>;
  /** Result of listing the spawn. */
  spawn: ILevelSpawnReport;
  /** Visuals of spawned objects that could not be read. */
  models: ReadonlyArray<RenderLoadFailure>;
}

/**
 * Lists everything that is not drawn as the level defines it.
 *
 * @param sources - Sources of the problems.
 * @returns Rows of textures, then surfaces, then sectors with their drawables, then spawned visuals.
 */
export function listLevelFindings(sources: ILevelFindingSources): Array<IEditorFinding> {
  return [
    ...listTextureFindings(sources.textures),
    ...listSurfaceFindings(sources.surfaces),
    ...listDrawableFindings(sources.skipped, sources.sectors),
    ...listSpawnFindings(sources.spawn, sources.models),
  ];
}
