import { EquipmentSprite, INVENTORY_ICON_GRID_SQUARE_BASE } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IEquipmentRect, toSpriteRect } from "@/core/sprite-equipment/lib";

interface IEquipmentSpriteIconProps extends BaseComponentProps {
  /** The whole sheet, or none while it is read, which leaves the icon's place empty. */
  sheet: Nullable<HTMLImageElement>;
  /** Where on it the icon is. */
  sprite: EquipmentSprite;
}

/**
 * One icon of an equipment sheet, as large as fits the box it is given and centred in it.
 */
export function EquipmentSpriteIcon({
  "data-testid": dataTestId = "equipment-sprite-icon",
  id,
  className,
  sheet,
  sprite,
}: IEquipmentSpriteIconProps): ReactElement {
  const { height, width, x, y }: IEquipmentRect = toSpriteRect({ size: INVENTORY_ICON_GRID_SQUARE_BASE }, sprite);

  return (
    <svg
      data-testid={dataTestId}
      id={id}
      className={className}
      viewBox={`0 0 ${width} ${height}`}
      role={"img"}
      aria-label={sprite.section}
    >
      {/* The inner one crops to the icon: the outer is cropped to its box, whose sides would show the icons beside. */}
      <svg width={width} height={height} viewBox={`${x} ${y} ${width} ${height}`}>
        {sheet ? <image href={sheet.src} width={sheet.naturalWidth} height={sheet.naturalHeight} /> : null}
      </svg>
    </svg>
  );
}
