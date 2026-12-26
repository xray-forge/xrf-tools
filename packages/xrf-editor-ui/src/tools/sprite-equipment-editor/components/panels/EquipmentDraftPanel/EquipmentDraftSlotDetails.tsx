import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { describeEquipmentDraftSlot, IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";

import { EquipmentDraftSlotPictures } from "./EquipmentDraftSlotPictures";

interface IEquipmentDraftSlotDetailsProps extends BaseComponentProps {
  slot: IEquipmentDraftSlot;
}

/**
 * Large pictures of the selected slot on the open and the new sheet, with the reason for the new one.
 */
export function EquipmentDraftSlotDetails({
  "data-testid": dataTestId = "equipment-draft-slot-details",
  id,
  className,
  slot,
}: IEquipmentDraftSlotDetailsProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("flex flex-col gap-1 border-b border-divider px-panel-content py-2", className)}
    >
      <EquipmentDraftSlotPictures slot={slot} pictureClassName={"h-24 min-w-0 flex-1"} />

      <Typography className={"wrap-anywhere"} variant={"body2"}>
        {slot.picture.sections.join(", ")}
      </Typography>

      <Typography className={"wrap-anywhere"} variant={"caption"} color={"text.secondary"}>
        {describeEquipmentDraftSlot(slot)}
      </Typography>
    </div>
  );
}
