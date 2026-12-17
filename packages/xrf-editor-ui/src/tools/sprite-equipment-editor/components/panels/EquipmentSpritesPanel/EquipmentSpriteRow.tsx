import { EEquipmentSlotClaim, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ListItemButton } from "@xrf/ui/list";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

interface IEquipmentSpriteRowProps extends BaseComponentProps {
  sprite: EquipmentSprite;
  isSelected: boolean;
  onReveal: () => void;
}

/**
 * One sprite: what it is, whether the packing tools act on it, where it sits, and which config declared it.
 */
export function EquipmentSpriteRow({
  "data-testid": dataTestId = "equipment-sprite-row",
  id,
  className,
  sprite,
  isSelected,
  onReveal,
}: IEquipmentSpriteRowProps): ReactElement {
  return (
    <ListItemButton
      data-testid={dataTestId}
      id={id}
      className={cn("block py-1", className)}
      selected={isSelected}
      onClick={onReveal}
    >
      <div className={"flex items-center gap-1"}>
        <Typography className={"grow break-all"} variant={"body2"}>
          {sprite.section}
        </Typography>

        {sprite.claim === EEquipmentSlotClaim.DECLARED ? (
          <Chip
            size={"small"}
            variant={"outlined"}
            color={"primary"}
            label={"icon"}
            title={"Declares $inventory_icon, so the packing tools act on it"}
          />
        ) : null}

        <Typography variant={"caption"} color={"text.secondary"}>
          {`${sprite.cells.x}:${sprite.cells.y}`}
        </Typography>
      </div>

      {sprite.origin ? (
        <Typography className={"break-all"} variant={"caption"} color={"text.secondary"}>
          {sprite.origin}
        </Typography>
      ) : null}
    </ListItemButton>
  );
}
