import { EditorFindingsList, IEditorFindingsListProps } from "@xrf/ui/editor/findings";
import { ReactElement } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";

/**
 * The docked Problems panel: a tool's findings under the panel's heading.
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
