import { useInjection } from "@wirestate/react";
import { EItemIconRender, EItemIconSource, Item } from "@xrf/ipc/types/xrf-item";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";
import { EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { IconDragArea } from "@/core/icons/components/IconDragArea";
import { IconFrame } from "@/core/icons/components/IconFrame";
import { IconPicture } from "@/core/icons/components/IconPicture";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { EquipmentSpriteIcon } from "@/core/sprite-equipment/components/EquipmentSpriteIcon";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Why changing how an item is drawn shows nowhere else for now.
 *
 * @param item - The item as its configs describe it.
 * @returns What to tell, or null where it shows.
 */
function describeOverruled(item: Item): Nullable<string> {
  const { icon, iconRender } = item;

  if (icon.source.kind === EItemIconSource.FILE || icon.source.kind === EItemIconSource.RENDERED) {
    return `The item has a picture of its own, ${icon.source.texture}, which is shown in place of its model.`;
  }

  return iconRender.kind === EItemIconRender.NEVER
    ? "Its configs keep the picture it has. Saving has it drawn from its model instead."
    : null;
}

/**
 * The picked item as the sheet on screen shows it, and as it is drawn with the settings below; dragging the drawn one
 * turns it.
 */
export function EquipmentIconPictures({
  "data-testid": dataTestId = "equipment-icon-pictures",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const editorService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const draftService: EquipmentDraftService = useInjection(EquipmentDraftService);
  const viewService: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);
  const iconService: EquipmentIconService = useInjection(EquipmentIconService);

  const { item, settings } = iconService;
  const { shown } = viewService;
  const sprite: Nullable<EquipmentSprite> = iconService.sprite;
  const overruled: Nullable<string> = item && describeOverruled(item.item);

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col gap-2", className)}>
      <div className={"flex flex-wrap items-start gap-2"}>
        {sprite ? (
          <IconFrame
            backdrop={EPictureBackdrop.GREY}
            columns={sprite.cells.width}
            rows={sprite.cells.height}
            caption={viewService.isDraftShown ? "New sheet" : "Open sheet"}
          >
            <EquipmentSpriteIcon
              className={"block size-full"}
              sheet={shown?.image ?? null}
              cellSize={shown?.cellSize ?? editorService.cellSize}
              cells={sprite.cells}
              label={`${sprite.section} on the sheet`}
            />
          </IconFrame>
        ) : null}

        {item && iconService.hasModel ? (
          <IconPicture
            className={"relative"}
            backdrop={EPictureBackdrop.GREY}
            columns={item.item.icon.cells.columns}
            rows={item.item.icon.cells.rows}
            density={draftService.density}
            picture={iconService.picture}
            label={`${item.item.section} drawn from its model`}
          >
            {settings ? <IconDragArea settings={settings} onChange={iconService.change} /> : null}
          </IconPicture>
        ) : null}
      </div>

      {overruled ? <EditorPopoverNote>{overruled}</EditorPopoverNote> : null}
    </div>
  );
}
