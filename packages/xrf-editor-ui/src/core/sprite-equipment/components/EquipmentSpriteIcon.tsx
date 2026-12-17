import { Rect } from "@xrf/ipc/types/xrf-math";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { toSheetRect } from "@/core/sprite-equipment/lib";

interface IEquipmentSpriteIconProps extends BaseComponentProps {
  /** The whole sheet, or none while it is read, which leaves the icon's place empty. */
  sheet: Nullable<HTMLImageElement>;
  /** Side of its cells in pixels. */
  cellSize: number;
  /** Where on it the icon is. */
  cells: Rect<number>;
  /** What the icon shows, for assistive technology. */
  label: string;
}

/**
 * One icon of an equipment sheet, as large as fits the box it is given and centred in it.
 */
export function EquipmentSpriteIcon({
  "data-testid": dataTestId = "equipment-sprite-icon",
  id,
  className,
  sheet,
  cellSize,
  cells,
  label,
}: IEquipmentSpriteIconProps): ReactElement {
  const { height, width, x, y }: Rect<number> = toSheetRect(cellSize, cells);

  return (
    <svg
      data-testid={dataTestId}
      aria-label={label}
      id={id}
      className={className}
      viewBox={`0 0 ${width} ${height}`}
      role={"img"}
    >
      {/* The inner one crops to the icon: the outer is cropped to its box, whose sides would show the icons beside. */}
      <svg width={width} height={height} viewBox={`${x} ${y} ${width} ${height}`}>
        {sheet ? <image href={sheet.src} width={sheet.naturalWidth} height={sheet.naturalHeight} /> : null}
      </svg>
    </svg>
  );
}
