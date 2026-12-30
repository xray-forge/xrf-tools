import { useInjection } from "@wirestate/react";
import { EItemIconSource, ItemIconSource } from "@xrf/ipc/types/xrf-item";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { IconFrame } from "@/core/icons/components/IconFrame";
import { IconPicture } from "@/core/icons/components/IconPicture";
import { VisualItemIcon } from "@/tools/xray-visuals-explorer/components/items/VisualItemIcon";
import { IVisualIconSettings } from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-settings";
import { IVisualItem } from "@/tools/xray-visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/xray-visuals-explorer/services/visual-icon";
import { VisualItemsService } from "@/tools/xray-visuals-explorer/services/visual-items";

/**
 * Caption of an item's current icon, by the source of its picture.
 */
const ICON_SOURCE_LABELS: Record<ItemIconSource["kind"], string> = {
  [EItemIconSource.FILE]: "Own icon file",
  [EItemIconSource.RENDERED]: "Saved render",
  [EItemIconSource.MODEL]: "Drawn by the game",
  [EItemIconSource.SHEET]: "Sheet icon",
};

/**
 * Last drawn icon, beside the current icon of the item when the model was opened from one.
 */
export function VisualIconPicture({
  "data-testid": dataTestId = "visual-icon-picture",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const iconService: VisualIconService = useInjection(VisualIconService);
  const itemsService: VisualItemsService = useInjection(VisualItemsService);

  const { backdrop } = iconService;
  const { columns, density, rows }: IVisualIconSettings = iconService.settings;
  const item: Nullable<IVisualItem> = itemsService.item;

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-wrap items-start gap-2", className)}>
      <IconPicture
        backdrop={backdrop}
        columns={columns}
        rows={rows}
        density={density}
        picture={iconService.shownIcon}
        label={"The model's icon"}
      />

      {item ? (
        <IconFrame
          data-testid={"visual-icon-original"}
          backdrop={backdrop}
          columns={item.icon.cells.columns}
          rows={item.icon.cells.rows}
          caption={ICON_SOURCE_LABELS[item.icon.source.kind]}
        >
          <VisualItemIcon className={"block size-full"} item={item} />
        </IconFrame>
      ) : null}
    </div>
  );
}
