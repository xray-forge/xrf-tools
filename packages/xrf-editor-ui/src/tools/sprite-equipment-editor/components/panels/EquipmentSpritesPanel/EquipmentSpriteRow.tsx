import { EEquipmentSlotClaim, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Chip } from "@xrf/ui/badge";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { CircleIcon } from "@xrf/ui/icons/circle";
import { ListItemButton } from "@xrf/ui/list";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

interface IEquipmentSpriteRowProps extends BaseComponentProps {
  sprite: EquipmentSprite;
  isSelected: boolean;
  /** Whether how the item is drawn is changed and not saved. */
  isUnsaved: boolean;
  onReveal: () => void;
}

/**
 * One sprite: what it is, whether it is changed and not saved, whether the packing tools act on it, where it sits, and
 * which config declared it.
 */
export function EquipmentSpriteRow({
  "data-testid": dataTestId = "equipment-sprite-row",
  id,
  className,
  sprite,
  isSelected,
  isUnsaved,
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

        {isUnsaved ? <CircleIcon aria-label={"Unsaved changes"} className={"text-badge text-warning"} /> : null}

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
