import { DialogFinding } from "@xrf/ipc/types/xrf-dialog";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EditorFindingsPanel } from "@/core/shell/chrome/EditorFindingsPanel";

export interface IDialogsFindingsPanelProps extends BaseComponentProps {
  findings: ReadonlyArray<DialogFinding>;
}

/**
 * Problems reported while reading the tool's project.
 */
export function DialogsFindingsPanel({
  "data-testid": dataTestId = "dialogs-editor-problems-panel",
  id,
  className,
  findings,
}: IDialogsFindingsPanelProps): ReactElement {
  return (
    <EditorFindingsPanel
      data-testid={dataTestId}
      id={id}
      className={className}
      findings={findings}
      rulePrefix={"dialog."}
      emptyDescription={"Every dialog and string table in this project read cleanly."}
    />
  );
}
