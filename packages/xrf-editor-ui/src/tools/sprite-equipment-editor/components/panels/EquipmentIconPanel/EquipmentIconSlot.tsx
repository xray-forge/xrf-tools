import { useInjection } from "@wirestate/react";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { EditorPopoverNote, EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { MenuItem } from "@xrf/ui/menu";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback } from "react";

import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { EquipmentSlotService } from "@/tools/sprite-equipment-editor/services/equipment-slot";

/** The value of the pick that leaves the slot to its items. */
const CHOSEN_BY_ITEMS: string = "";

/**
 * The slot the picked item shares with others: which of them the new sheet shows there, and laying the item alone in
 * the nearest free cells, as Alt and a drag on the sheet lay it anywhere. Nothing where it shares none.
 */
export function EquipmentIconSlot({
  "data-testid": dataTestId = "equipment-icon-slot",
  id,
  className,
}: BaseComponentProps): Nullable<ReactElement> {
  const draftService: EquipmentDraftService = useInjection(EquipmentDraftService);
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);
  const iconService: EquipmentIconService = useInjection(EquipmentIconService);
  const slotService: EquipmentSlotService = useInjection(EquipmentSlotService);

  const { items, picked } = slotService;
  const section: Nullable<string> = iconService.sprite?.section ?? null;
  const ownPlace: Nullable<Rect<number>> = section ? gridService.findOwnPlace(section) : null;

  const onPick = useCallback((value: string) => slotService.pick(value || null), [slotService]);
  const onGiveOwnSlot = useCallback(() => section && gridService.giveOwnSlot(section), [gridService, section]);

  if (!section || items.length === 0) {
    return null;
  }

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col items-start", className)}>
      {draftService.draft ? (
        <EditorPopoverSelectRow
          className={"self-stretch"}
          label={"Shown"}
          description={"Which of the items sharing this slot the new sheet shows; most alike unless one is picked"}
          value={picked ?? CHOSEN_BY_ITEMS}
          onChange={onPick}
        >
          <MenuItem value={CHOSEN_BY_ITEMS}>Most alike</MenuItem>

          {items.map((it: EquipmentSprite) => (
            <MenuItem key={it.section} value={it.section}>
              {it.section}
            </MenuItem>
          ))}
        </EditorPopoverSelectRow>
      ) : null}

      <Button
        data-testid={"equipment-icon-own-slot"}
        className={"mt-2"}
        size={"small"}
        variant={"outlined"}
        disabled={!ownPlace}
        onClick={onGiveOwnSlot}
      >
        Give its own slot
      </Button>

      {ownPlace ? null : <EditorPopoverNote className={"mt-1"}>No free cells fit it alone.</EditorPopoverNote>}
    </div>
  );
}
