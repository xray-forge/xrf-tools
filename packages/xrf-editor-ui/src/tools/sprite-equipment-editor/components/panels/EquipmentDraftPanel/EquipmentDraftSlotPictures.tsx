import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { EquipmentSpriteIcon } from "@/core/sprite-equipment/components/EquipmentSpriteIcon";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";

/**
 * Light tile, because dark icons would be lost on the panel's own background.
 */
const TILE_CLASS_NAME: string = "rounded-control bg-viewport-backdrop-grey";

interface IEquipmentDraftSlotPicturesProps extends BaseComponentProps {
  slot: IEquipmentDraftSlot;
  /** Classes that size each picture. */
  pictureClassName: string;
}

/**
 * Pictures of one slot on the open sheet and on the new one, side by side.
 */
export function EquipmentDraftSlotPictures({
  "data-testid": dataTestId = "equipment-draft-slot-pictures",
  id,
  className,
  slot,
  pictureClassName,
}: IEquipmentDraftSlotPicturesProps): ReactElement {
  const { current, next }: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex gap-1", className)}>
      <EquipmentSpriteIcon
        className={cn(TILE_CLASS_NAME, pictureClassName)}
        sheet={current}
        cells={slot.picture.cells}
        label={`${slot.section} on the open sheet`}
      />

      <EquipmentSpriteIcon
        className={cn(TILE_CLASS_NAME, pictureClassName)}
        sheet={next}
        cells={slot.picture.cells}
        label={`${slot.section} on the new sheet`}
      />
    </div>
  );
}
