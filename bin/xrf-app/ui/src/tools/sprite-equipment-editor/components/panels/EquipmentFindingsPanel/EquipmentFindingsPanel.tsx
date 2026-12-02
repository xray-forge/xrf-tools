import { useInjection } from "@wirestate/react";
import { IEditorFinding } from "@xrf/ui/editor/findings";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EditorFindingsPanel } from "@/core/shell/chrome/EditorFindingsPanel";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { toEquipmentFindings } from "./equipment-findings";

/**
 * Everything worth saying about the open sheet that is not an occupant.
 */
export function EquipmentFindingsPanel({
  "data-testid": dataTestId = "equipment-problems-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const spriteEquipmentService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const gridService: EquipmentGridService = useInjection(EquipmentGridService);

  const findings: Array<IEditorFinding> = toEquipmentFindings(
    spriteEquipmentService.spriteImage.value?.metadata ?? null,
    gridService.layout
  );

  return (
    <EditorFindingsPanel
      data-testid={dataTestId}
      id={id}
      className={className}
      findings={findings}
      emptyDescription={"The sheet was read, its configuration resolved, and every icon fits on it."}
    />
  );
}
