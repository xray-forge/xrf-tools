import { useInjection } from "@wirestate/react";
import { EItemIconSource, ItemIconSource, VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { XrayLogicalPath } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useEffect } from "react";

import { EquipmentSpriteIcon } from "@/core/sprite-equipment/components/EquipmentSpriteIcon";
import { IVisualItem } from "@/tools/xray-visuals-explorer/lib/items/visual-items";
import { VisualItemPicturesService } from "@/tools/xray-visuals-explorer/services/visual-item-pictures";
import { VisualItemsService } from "@/tools/xray-visuals-explorer/services/visual-items";

interface IVisualItemIconProps extends BaseComponentProps {
  item: IVisualItem;
}

/**
 * Current icon of an item in the opened folder, from any source, scaled to fit its box.
 */
export function VisualItemIcon({
  "data-testid": dataTestId = "visual-item-icon",
  id,
  className,
  item,
}: IVisualItemIconProps): ReactElement {
  const itemsService: VisualItemsService = useInjection(VisualItemsService);

  const picturesService: VisualItemPicturesService = useInjection(VisualItemPicturesService);

  const { value: list } = itemsService.list;
  const source: ItemIconSource = item.icon.source;
  const sheet: Nullable<XrayLogicalPath> = source.kind === EItemIconSource.SHEET ? (list?.sheet ?? null) : null;
  const texture: Nullable<XrayLogicalPath> = "texture" in source ? source.texture : sheet;
  const picture: Nullable<HTMLImageElement> = texture === null ? null : picturesService.find(texture);

  useEffect(() => {
    // Listing the items again drops every picture, so the texture is then read again.
    if (texture && !picture) {
      void picturesService.read(texture);
    }
  }, [list, picture, picturesService, texture]);

  if (source.kind === EItemIconSource.SHEET) {
    return (
      <EquipmentSpriteIcon
        data-testid={dataTestId}
        id={id}
        className={className}
        sheet={picture && { cellSize: list?.cellSize ?? VANILLA_ICON_CELL_SIZE, holes: [], image: picture, layers: [] }}
        cells={source.cells}
        label={item.section}
      />
    );
  }

  return (
    <img
      data-testid={dataTestId}
      id={id}
      className={cn("object-contain", className)}
      src={picture?.src}
      alt={item.section}
    />
  );
}
