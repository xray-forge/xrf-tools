import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ILevelSpawnReport } from "@/core/level/lib/spawn/level-spawn-report";

import { ELevelFindingRule } from "./level-finding-rule";

/** What the game keeps every level's spawn in, which a failure to read it names. */
const SPAWN_FILE: string = "spawns\\all.spawn";

/**
 * The spawn where it could not be listed, which leaves no spawned object drawn, then every visual the spawned objects
 * name that could not be read, so none of the objects standing as it is drawn.
 *
 * @param report - What the spawn's listing came to.
 * @param models - The visuals that could not be read.
 * @returns The rows, the spawn's first, each visual's by its path.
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
