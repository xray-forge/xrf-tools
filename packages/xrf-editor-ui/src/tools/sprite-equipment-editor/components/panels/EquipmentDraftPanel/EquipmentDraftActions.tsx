import { useInjection } from "@wirestate/react";
import { THoldHandlers, useHold } from "@xrf/react/hold";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { CompareIcon } from "@xrf/ui/icons/compare";
import { DeleteIcon } from "@xrf/ui/icons/delete";
import { ReactElement } from "react";

import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";

/**
 * What can be done with a sheet made anew: compare it with the open one, or take the open one's pictures again. The
 * sheet's Save writes it.
 */
export function EquipmentDraftActions(): ReactElement {
  const draftService: EquipmentDraftService = useInjection(EquipmentDraftService);
  const viewService: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);

  const isBusy: boolean = draftService.isBusy;
  const compareHold: THoldHandlers = useHold(viewService.setCompared);

  return (
    <>
      <EditorIconAction
        {...compareHold}
        label={"Hold to compare"}
        description={viewService.isDraftChosen ? "Hold to see the open sheet" : "Hold to see the new sheet"}
        icon={<CompareIcon />}
        isActive={viewService.isCompared}
        isDisabled={!viewService.next}
      />

      <EditorIconAction
        label={"Discard new sheet"}
        description={"Take the open sheet's own pictures again; undo brings the new sheet back"}
        icon={<DeleteIcon />}
        isDisabled={isBusy}
        onClick={draftService.discard}
      />
    </>
  );
}
