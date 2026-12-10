import { RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";
import { EVisualSkipCause, SectorSkip } from "@xrf/ipc/types/xrf-visual";
import { WorldSectorSkip } from "@xrf/ipc/types/xrf-world";
import { IEditorFinding } from "@xrf/ui/editor/findings";

import { ELevelFindingRule } from "@/tools/level-viewer/lib/findings/level-finding-rule";

/**
 * What the sectors could not pack, which is geometry simply absent from the picture: a sector that could not be read
 * at all, then each drawable of one that was.
 *
 * @param skipped - What the resident packs could not read.
 * @param sectors - The sectors that could not be read, by their index.
 * @returns The rows, each naming the sector, and the visual where one was left out.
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

/** Whether the reader does not model the form, or the form is broken. */
function describeCause(skip: SectorSkip): string {
  return skip.cause === EVisualSkipCause.UNSUPPORTED ? "Stored in a form the reader does not model" : "Malformed";
}
