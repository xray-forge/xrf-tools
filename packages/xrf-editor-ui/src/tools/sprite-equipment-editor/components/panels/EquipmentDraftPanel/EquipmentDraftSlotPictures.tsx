import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { EquipmentSpriteIcon } from "@/core/sprite-equipment/components/EquipmentSpriteIcon";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/** A light tile, as the dark half of an icon would be lost on the panel itself. */
const TILE_CLASS_NAME: string = "rounded-control bg-viewport-backdrop-grey";

interface IEquipmentDraftSlotPicturesProps extends BaseComponentProps {
  slot: IEquipmentDraftSlot;
  /** Classes sizing each of the two. */
  pictureClassName: string;
}

/**
 * One slot as the open sheet shows it, and beside it as the new one does.
 */
export function EquipmentDraftSlotPictures({
  "data-testid": dataTestId = "equipment-draft-slot-pictures",
  id,
  className,
  slot,
  pictureClassName,
}: IEquipmentDraftSlotPicturesProps): ReactElement {
  const editorService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const { current, next }: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);

  const { cellSize } = editorService;

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex gap-1", className)}>
      <EquipmentSpriteIcon
        className={cn(TILE_CLASS_NAME, pictureClassName)}
        sheet={current?.image ?? null}
        cellSize={current?.cellSize ?? cellSize}
        cells={slot.picture.cells}
        label={`${slot.section} on the open sheet`}
      />

      <EquipmentSpriteIcon
        className={cn(TILE_CLASS_NAME, pictureClassName)}
        sheet={next?.image ?? null}
        cellSize={next?.cellSize ?? cellSize}
        cells={slot.picture.cells}
        label={`${slot.section} on the new sheet`}
      />
    </div>
  );
}
