import { ArchiveDetailEntry } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ArchiveDetailObjectRow } from "./ArchiveDetailObjectRow";

interface IArchiveDetailObjectsSectionProps extends BaseComponentProps {
  entries: Array<ArchiveDetailEntry>;
}

/**
 * Section with the objects of a detail library, in file order.
 */
export function ArchiveDetailObjectsSection({
  "data-testid": dataTestId = "archive-detail-objects-section",
  id,
  className,
  entries,
}: IArchiveDetailObjectsSectionProps): ReactElement {
  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={`Objects (${entries.length})`}
      caption={"Planted corners rather than slots: one slot plants up to four objects"}
    >
      {entries.map((entry: ArchiveDetailEntry) => (
        <ArchiveDetailObjectRow key={entry.index} entry={entry} />
      ))}
    </EditorPanelSection>
  );
}
