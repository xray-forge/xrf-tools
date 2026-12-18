import { Rect } from "@xrf/ipc/types/xrf-math";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IEquipmentSheetLayer, IEquipmentSheetPicture, toSeenLayers } from "@/core/sprite-equipment/lib";

interface IEquipmentSpriteIconProps extends BaseComponentProps {
  /** The whole sheet, or none while it is read, which leaves the icon's place empty. */
  sheet: Nullable<IEquipmentSheetPicture>;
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
  cells,
  label,
}: IEquipmentSpriteIconProps): ReactElement {
  const { height, width, x, y }: Rect<number> = cells;
  const seen = sheet && toSeenLayers(sheet, cells);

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
        {sheet && seen?.isImageSeen ? (
          <image
            href={sheet.image.src}
            width={sheet.image.naturalWidth / sheet.cellSize}
            height={sheet.image.naturalHeight / sheet.cellSize}
          />
        ) : null}

        {sheet && seen
          ? seen.layers.map(({ cells: laid, crop, image }: IEquipmentSheetLayer) =>
              crop ? (
                // Cut from a whole sheet: the image sits where the cut lands on the cells, clipped to them.
                <svg
                  key={`${image.src}:${crop.x}:${crop.y}`}
                  {...laid}
                  viewBox={`${crop.x} ${crop.y} ${crop.width} ${crop.height}`}
                >
                  <image
                    href={image.src}
                    width={image.naturalWidth / sheet.cellSize}
                    height={image.naturalHeight / sheet.cellSize}
                  />
                </svg>
              ) : (
                <image key={image.src} href={image.src} {...laid} />
              )
            )
          : null}
      </svg>
    </svg>
  );
}
