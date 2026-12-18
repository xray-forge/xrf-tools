import { EEquipmentSlotClaim, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { assertExhaustive, Nullable } from "@xrf/types";
import { alpha, Theme } from "@xrf/ui/theme/styles";

import { EEquipmentDraftStatus } from "@/tools/sprite-equipment-editor/lib/draft";

/**
 * What each part of the lattice is drawn in.
 *
 * Alpha throughout, because all of it is drawn over the picture being inspected: the icons have to stay readable
 * through the marks that explain them.
 */
export interface IEquipmentGridPalette {
  /** Lattice lines. */
  line: string;
  /** A slot whose section declares an icon of its own, which the packing tools act on. */
  declared: string;
  /** A slot inferred from grid fields alone, drawn weaker because nothing authored says an icon is there. */
  probable: string;
  /** A slot of a new sheet whose picture could not be had. */
  failed: string;
  /** A slot of a new sheet whose items look unlike each other. */
  disputed: string;
  /** A slot of a new sheet that has nothing better than what it showed. */
  kept: string;
  /** The region past the edge of the picture, which nothing can ever be drawn in. */
  outside: string;
  /** Outline of a rectangle reaching into that region. */
  outsideEdge: string;
  /** Cell under the pointer. */
  hover: string;
  /** Cell whose sprites are being shown. */
  selected: string;
  /** Outline of that cell. */
  selectedEdge: string;
  /** Outline of a slot dragged where it cannot lie. */
  refusedEdge: string;
}

/**
 * Reads the overlay's colours off the active theme.
 *
 * @param theme - Theme in force.
 * @returns What each part of the lattice is drawn in.
 */
export function toEquipmentGridPalette(theme: Theme): IEquipmentGridPalette {
  return {
    declared: alpha(theme.palette.primary.main, 0.3),
    disputed: alpha(theme.palette.warning.main, 0.35),
    failed: alpha(theme.palette.error.main, 0.35),
    hover: alpha(theme.palette.common.white, 0.28),
    kept: alpha(theme.palette.common.black, 0.45),
    line: alpha(theme.palette.common.black, 0.45),
    // Half the weight of a declared slot, and no more: on Anomaly every one of the 2,096 sprites is probable, so a
    // treatment faint enough to read as absent would wash out the whole sheet.
    probable: alpha(theme.palette.primary.main, 0.15),
    outside: alpha(theme.palette.error.main, 0.2),
    outsideEdge: alpha(theme.palette.error.light, 0.9),
    refusedEdge: alpha(theme.palette.error.main, 0.95),
    selected: alpha(theme.palette.primary.main, 0.55),
    selectedEdge: alpha(theme.palette.primary.light, 0.95),
  };
}

/**
 * How strongly one sprite's slot is shaded.
 *
 * @param palette - Colours in force.
 * @param sprite - Section occupying the slot.
 * @returns The fill that says whether an icon there was authored or inferred.
 */
export function toClaimFill(palette: IEquipmentGridPalette, sprite: EquipmentSprite): string {
  return sprite.claim === EEquipmentSlotClaim.DECLARED ? palette.declared : palette.probable;
}

/**
 * How a slot of a new sheet is shaded: only where it is worth a look, or shows what it did, as what was drawn speaks
 * for itself.
 *
 * @param palette - Colours in force.
 * @param status - What became of the slot.
 * @returns The fill, or none.
 */
export function toDraftFill(palette: IEquipmentGridPalette, status: EEquipmentDraftStatus): Nullable<string> {
  switch (status) {
    case EEquipmentDraftStatus.FAILED:
      return palette.failed;

    case EEquipmentDraftStatus.DISPUTED:
    case EEquipmentDraftStatus.MIXED:
      return palette.disputed;

    case EEquipmentDraftStatus.UNPICTURED:
      return palette.kept;

    case EEquipmentDraftStatus.MODEL:
    case EEquipmentDraftStatus.PICTURE:
      return null;

    default:
      return assertExhaustive(status);
  }
}
