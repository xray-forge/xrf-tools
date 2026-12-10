import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material";
import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldSectorSkip } from "@xrf/ipc/types/xrf-world";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { listTextureFindings } from "@/core/level/lib/findings/level-texture-findings";
import { ILevelSpawnReport } from "@/core/level/lib/spawn/level-spawn-report";
import { ILevelTextureFinding } from "@/core/level/lib/texture/level-texture-report";

import { listDrawableFindings } from "./level-drawable-findings";
import { listSpawnFindings } from "./level-spawn-findings";
import { listSurfaceFindings } from "./level-surface-findings";

/** Everything a level's problems are listed from. */
export interface ILevelFindingSources {
  /** What the texture set has to say, which is a reference and a reason. */
  textures: ReadonlyArray<ILevelTextureFinding>;
  /** The level's resolved shader table, in its own order. */
  surfaces: ReadonlyArray<XraySurfaceDescriptor>;
  /** What the resident packs could not read. */
  skipped: ReadonlyArray<WorldSectorSkip>;
  /** The sectors that could not be read at all, by their index. */
  sectors: ReadonlyArray<RenderLoadFailure>;
  /** What the spawn's listing came to. */
  spawn: ILevelSpawnReport;
  /** The visuals spawned objects name that could not be read. */
  models: ReadonlyArray<RenderLoadFailure>;
}

/**
 * Everything the viewer could not draw as the level asked, as rows.
 *
 * @param sources - What the problems are listed from.
 * @returns The rows, textures first, then surfaces, sectors and their drawables, and spawned visuals.
 */
export function listLevelFindings(sources: ILevelFindingSources): Array<IEditorFinding> {
  return [
    ...listTextureFindings(sources.textures),
    ...listSurfaceFindings(sources.surfaces),
    ...listDrawableFindings(sources.skipped, sources.sectors),
    ...listSpawnFindings(sources.spawn, sources.models),
  ];
}
