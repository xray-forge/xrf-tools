import { Rect } from "@xrf/ipc/types/xrf-math";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { IEquipmentSheetLayer, IEquipmentSheetPicture, toSeenLayers } from "@/core/sprite-equipment/lib";

interface IEquipmentSpriteIconProps extends BaseComponentProps {
  /** Whole sheet, or null while it loads, which leaves the icon's place empty. */
  sheet: Nullable<IEquipmentSheetPicture>;
  /** Cells of the icon on the sheet. */
  cells: Rect<number>;
  /** Description of the icon for assistive technology. */
  label: string;
}

/**
 * One icon of an equipment sheet, scaled to fit its box and centred in it.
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
      {/* Crops to the icon. The outer svg alone crops to its box, so neighbouring icons would show at the sides. */}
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
                // Part of a whole sheet: the image is offset so the crop lands on the cells, and clipped to them.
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
