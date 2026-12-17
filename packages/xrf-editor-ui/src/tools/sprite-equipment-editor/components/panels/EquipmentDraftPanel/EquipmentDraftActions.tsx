import { useInjection } from "@wirestate/react";
import { THoldHandlers, useHold } from "@xrf/react/hold";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { CompareIcon } from "@xrf/ui/icons/compare";
import { DeleteIcon } from "@xrf/ui/icons/delete";
import { SaveAltIcon } from "@xrf/ui/icons/save-alt";
import { ReactElement } from "react";

import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";

/**
 * What can be done with a sheet made anew: compare it with the open one, save it, let it go.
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
        label={"Save new sheet"}
        description={"Save the new sheet as a texture or a PNG"}
        icon={<SaveAltIcon />}
        isDisabled={isBusy}
        onClick={() => void draftService.save()}
      />

      <EditorIconAction
        label={"Discard new sheet"}
        description={"Let the new sheet go; the open one stays as it is"}
        icon={<DeleteIcon />}
        isDisabled={isBusy}
        onClick={draftService.discard}
      />
    </>
  );
}
