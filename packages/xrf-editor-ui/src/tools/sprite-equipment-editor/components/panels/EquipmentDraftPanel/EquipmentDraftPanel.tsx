import { useInjection } from "@wirestate/react";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Nullable } from "@xrf/types";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDraftActions } from "./EquipmentDraftActions";
import { EquipmentDraftControls } from "./EquipmentDraftControls";
import { EquipmentDraftSlots } from "./EquipmentDraftSlots";

/**
 * Makes the open sheet anew from its items' models, says what became of each slot, and saves it.
 */
export function EquipmentDraftPanel({
  "data-testid": dataTestId = "equipment-draft-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const editorService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const draftService: EquipmentDraftService = useInjection(EquipmentDraftService);

  const sheet: Nullable<EquipmentSpriteMetadata> = editorService.sprite.value;

  if (!sheet?.canCompose) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"New sheet"}>
        <EditorPanelEmpty
          label={
            sheet
              ? "Only the inventory sheet of a game folder can be made from models. Open it with the folder's configs."
              : "No sheet open. Open one to make it anew from its items' models."
          }
        />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"New sheet"}
      actions={draftService.draft ? <EquipmentDraftActions /> : null}
    >
      <div className={"flex h-full min-h-0 flex-col"}>
        <EquipmentDraftControls className={"shrink-0"} />

        {draftService.draft ? <EquipmentDraftSlots className={"min-h-0 grow"} /> : null}
      </div>
    </EditorPanel>
  );
}
