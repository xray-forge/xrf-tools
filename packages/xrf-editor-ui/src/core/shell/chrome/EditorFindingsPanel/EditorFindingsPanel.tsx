import { EditorFindingsList, IEditorFindingsListProps } from "@xrf/ui/editor/findings";
import { ReactElement } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";

/**
 * Docked Problems panel with a tool's findings.
 */
export function EditorFindingsPanel({
  "data-testid": dataTestId = "editor-problems-panel",
  id,
  className,
  ...list
}: IEditorFindingsListProps): ReactElement {
  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Problems"}>
      <EditorFindingsList {...list} />
    </EditorPanel>
  );
}
