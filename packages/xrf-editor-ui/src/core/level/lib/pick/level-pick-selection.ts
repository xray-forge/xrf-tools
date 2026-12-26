import { ERenderSelectionTarget, RenderSelection } from "@xrf/ipc/types/xrf-renderer-contract";
import { parseHexColor, toRawColor } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { VIEWPORT_INK } from "@xrf/ui/theme";

import { getLevelObjectKind, getLevelSpawnIndex } from "@/core/level/lib/objects/level-object-kinds";
import { ELevelPick, TLevelPick } from "@/core/level/lib/pick/level-pick";

/**
 * Outline colour: the accent of the viewport palette, which is dark in every colour scheme.
 */
const SELECTION_COLOR: [number, number, number] = toRawColor(parseHexColor(VIEWPORT_INK.accent));

/**
 * Returns the selection that outlines a model of the world.
 *
 * @param object - Index that the model's source gave it.
 */
export function toLevelSpawnSelection(object: number): RenderSelection {
  return { color: SELECTION_COLOR, target: { kind: ERenderSelectionTarget.SPAWN, object } };
}

/**
 * Returns the selection that outlines a pick.
 *
 * @param pick - Current pick, or null for none.
 * @returns The selection, or null when there is nothing to outline: no pick, an object without a model, or an impostor.
 */
export function toLevelPickSelection(pick: Nullable<TLevelPick>): Nullable<RenderSelection> {
  if (!pick) {
    return null;
  }

  if (pick.kind === ELevelPick.OBJECT) {
    const index: Nullable<number> = getLevelSpawnIndex(pick.object.id);

    return index !== null && getLevelObjectKind(pick.object.kind).isDrawn ? toLevelSpawnSelection(index) : null;
  }

  return pick.isImpostor
    ? null
    : {
        color: SELECTION_COLOR,
        target: {
          kind: ERenderSelectionTarget.SURFACE,
          mesh: pick.mesh,
          place: pick.place,
          sector: pick.sector,
          shaderId: pick.shaderId,
        },
      };
}
