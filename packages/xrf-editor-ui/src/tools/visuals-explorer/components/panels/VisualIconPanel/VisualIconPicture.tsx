import { useInjection } from "@wirestate/react";
import { EItemIconSource, ItemIconSource } from "@xrf/ipc/types/xrf-item";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { VisualItemIcon } from "@/tools/visuals-explorer/components/items/VisualItemIcon";
import { IVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { IVisualItem } from "@/tools/visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualItemsService } from "@/tools/visuals-explorer/services/visual-items";

import { VisualIconFrame } from "./VisualIconFrame";

/** What the icon an item has now is called, by where its picture comes from. */
const ICON_SOURCE_LABELS: Record<ItemIconSource["kind"], string> = {
  [EItemIconSource.FILE]: "Own icon file",
  [EItemIconSource.RENDERED]: "Saved render",
  [EItemIconSource.MODEL]: "Drawn by the game",
  [EItemIconSource.SHEET]: "Sheet icon",
};

/**
 * The icon as last taken, with the one the item has now beside it where the model was opened as an item.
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
  const { error, isLoading, value: icon } = iconService.icon;
  const url: Nullable<string> = (iconService.isCompared ? iconService.unfinished : null) ?? icon;
  const item: Nullable<IVisualItem> = itemsService.item;

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-wrap items-start gap-2", className)}>
      <VisualIconFrame
        backdrop={backdrop}
        columns={columns}
        rows={rows}
        caption={error ? error.message : `${columns * density} × ${rows * density} pixels`}
        isFailed={error !== null}
      >
        {url ? (
          <img
            className={cn("block size-full object-contain", isLoading ? "opacity-60" : null)}
            src={url}
            alt={"The model's icon"}
          />
        ) : null}
      </VisualIconFrame>

      {item ? (
        <VisualIconFrame
          data-testid={"visual-icon-original"}
          backdrop={backdrop}
          columns={item.icon.cells.columns}
          rows={item.icon.cells.rows}
          caption={ICON_SOURCE_LABELS[item.icon.source.kind]}
        >
          <VisualItemIcon className={"block size-full"} item={item} />
        </VisualIconFrame>
      ) : null}
    </div>
  );
}
