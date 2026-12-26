import { Rect } from "@xrf/ipc/types/xrf-math";
import { EEquipmentSlotClaim, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { assertExhaustive, Nullable, Optional } from "@xrf/types";
import { alpha, Theme } from "@xrf/ui/theme/styles";

import { EEquipmentDraftStatus } from "@/tools/sprite-equipment-editor/lib/draft";

/**
 * Colours of the grid overlay, all translucent so the icons under it stay readable.
 */
export interface IEquipmentGridPalette {
  /** Lattice lines. */
  line: string;
  /** Slot whose section declares `$inventory_icon`, which the packing tools act on. */
  declared: string;
  /** Slot inferred from the grid fields alone, shaded weaker than a declared one. */
  probable: string;
  /** Outline of a slot claimed by several sections. */
  sharedEdge: string;
  /** Slot of a new sheet whose item could not be drawn. */
  failed: string;
  /** Slot of a new sheet whose items look different. */
  disputed: string;
  /** Slot of a new sheet that keeps the old picture because no item has another. */
  kept: string;
  /** Area outside the sheet. */
  outside: string;
  /** Outline of a sprite that reaches outside the sheet. */
  outsideEdge: string;
  /** Cell under the pointer. */
  hover: string;
  /** Selected cell. */
  selected: string;
  /** Outline of the selected cell or slot, and of a valid drag target. */
  selectedEdge: string;
  /** Outline of a drag target where the slot cannot be placed. */
  refusedEdge: string;
}

/**
 * Shading of one claimed slot.
 */
export interface IEquipmentClaimShade {
  cells: Rect<number>;
  fill: string;
  /** Whether several sections claim the slot. */
  isShared: boolean;
}

/**
 * Creates the overlay's colours from the theme.
 *
 * @param theme - Active theme.
 * @returns Colour of each part of the overlay.
 */
export function toEquipmentGridPalette(theme: Theme): IEquipmentGridPalette {
  return {
    declared: alpha(theme.palette.primary.main, 0.3),
    disputed: alpha(theme.palette.warning.main, 0.35),
    failed: alpha(theme.palette.error.main, 0.35),
    hover: alpha(theme.palette.common.white, 0.28),
    kept: alpha(theme.palette.common.black, 0.45),
    line: alpha(theme.palette.common.black, 0.45),
    // Half the strength of a declared slot. It has to stay visible, because all 2,096 sprites of the extended tree are
    // probable.
    probable: alpha(theme.palette.primary.main, 0.15),
    outside: alpha(theme.palette.error.main, 0.2),
    outsideEdge: alpha(theme.palette.error.light, 0.9),
    refusedEdge: alpha(theme.palette.error.main, 0.95),
    selected: alpha(theme.palette.primary.main, 0.55),
    selectedEdge: alpha(theme.palette.primary.light, 0.95),
    sharedEdge: alpha(theme.palette.primary.light, 0.7),
  };
}

/**
 * Creates one shade per claimed slot, regardless of how many sections share it, so shared icons stay readable.
 *
 * A slot is shaded as declared when any of its sections declares it. Slots that only overlap are shaded separately, so
 * the overlap shows darker.
 *
 * @param palette - Colours of the overlay.
 * @param sprites - Sprites that claim the slots.
 * @returns The shades, in the order the slots first appear.
 */
export function toClaimShades(
  palette: IEquipmentGridPalette,
  sprites: ReadonlyArray<EquipmentSprite>
): Array<IEquipmentClaimShade> {
  const shades: Map<string, IEquipmentClaimShade> = new Map();

  for (const sprite of sprites) {
    const { x, y, width, height } = sprite.cells;
    const key: string = `${x}:${y}:${width}:${height}`;
    const shade: Optional<IEquipmentClaimShade> = shades.get(key);
    const isDeclared: boolean = sprite.claim === EEquipmentSlotClaim.DECLARED;

    if (!shade) {
      shades.set(key, { cells: sprite.cells, fill: isDeclared ? palette.declared : palette.probable, isShared: false });
    } else {
      shade.isShared = true;
      shade.fill = isDeclared ? palette.declared : shade.fill;
    }
  }

  return [...shades.values()];
}

/**
 * Returns the shade of a new sheet's slot, for those to check and those that keep the old picture.
 *
 * @param palette - Colours of the overlay.
 * @param status - Status of the slot.
 * @returns The fill, or null when the slot is not shaded.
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

    case EEquipmentDraftStatus.PICKED:
    case EEquipmentDraftStatus.MODEL:
    case EEquipmentDraftStatus.PICTURE:
      return null;

    default:
      return assertExhaustive(status);
  }
}
