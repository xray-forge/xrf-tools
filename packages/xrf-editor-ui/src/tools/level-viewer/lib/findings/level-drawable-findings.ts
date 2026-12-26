import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { EVisualSkipCause, SectorSkip } from "@xrf/ipc/types/xrf-visual";
import { WorldSectorSkip } from "@xrf/ipc/types/xrf-world";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelFindingRule } from "@/tools/level-viewer/lib/findings/level-finding-rule";

/**
 * Lists the geometry missing from the picture: sectors that could not be read, then drawables that were not packed.
 *
 * @param skipped - Drawables that the resident packs could not read.
 * @param sectors - Sectors that could not be read, by index.
 * @returns Rows that name the sector, and the visual for a drawable.
 */
export function listDrawableFindings(
  skipped: ReadonlyArray<WorldSectorSkip>,
  sectors: ReadonlyArray<RenderLoadFailure> = []
): Array<IEditorFinding> {
  return [
    ...sectors.map(({ name, reason }: RenderLoadFailure) => ({
      message: `Nothing of it is drawn: ${reason}`,
      rule: ELevelFindingRule.DRAWABLE,
      subject: `sector ${name}`,
    })),
    ...skipped.map(({ sector, skip }: WorldSectorSkip) => ({
      message: `${describeCause(skip)}: ${skip.reason}`,
      rule: ELevelFindingRule.DRAWABLE,
      subject: `sector ${sector}, visual ${skip.drawable}`,
    })),
  ];
}

/**
 * Describes whether the drawable's format is not supported or its data is broken.
 */
function describeCause(skip: SectorSkip): string {
  return skip.cause === EVisualSkipCause.UNSUPPORTED ? "Stored in a form the reader does not model" : "Malformed";
}
