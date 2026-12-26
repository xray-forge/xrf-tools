import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ILevelSpawnReport } from "@/core/level/lib/spawn/level-spawn-report";

import { ELevelFindingRule } from "./level-finding-rule";

/**
 * File with the spawn of every level, named when it cannot be read.
 */
const SPAWN_FILE: string = "spawns\\all.spawn";

/**
 * Lists the problems that leave spawned objects out: a spawn that could not be listed, and visuals that could not be
 * read.
 *
 * @param report - Result of listing the spawn.
 * @param models - Visuals that could not be read.
 * @returns Row of the spawn first, then a row per visual with its path.
 */
export function listSpawnFindings(
  report: ILevelSpawnReport,
  models: ReadonlyArray<RenderLoadFailure> = []
): Array<IEditorFinding> {
  const spawn: Array<IEditorFinding> = report.failure
    ? [{ message: `No spawned object is drawn: ${report.failure}`, rule: ELevelFindingRule.SPAWN, subject: SPAWN_FILE }]
    : [];

  return [
    ...spawn,
    ...models.map(({ name, reason }: RenderLoadFailure) => ({
      message: `Its objects are not drawn: ${reason}`,
      rule: ELevelFindingRule.SPAWN,
      subject: name,
    })),
  ];
}
