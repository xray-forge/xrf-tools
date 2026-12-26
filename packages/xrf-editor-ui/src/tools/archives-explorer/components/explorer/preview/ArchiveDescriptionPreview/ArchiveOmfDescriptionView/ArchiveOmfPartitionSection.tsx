import { ArchiveOmfPart } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

interface IArchiveOmfPartitionSectionProps extends BaseComponentProps {
  parts: Array<ArchiveOmfPart>;
}

/**
 * Section with the parts of the bank's partition, which its cycles play on.
 */
export function ArchiveOmfPartitionSection({
  "data-testid": dataTestId = "archive-omf-partition-section",
  id,
  className,
  parts,
}: IArchiveOmfPartitionSectionProps): ReactElement {
  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Partition"}
      caption={"Parts in the order the bank declares them, which is the order their indices count in"}
    >
      {parts.map((part: ArchiveOmfPart, index: number) => (
        <EditorPanelProperty
          isInline
          key={`${index}-${part.name}`}
          label={part.name}
          value={`${part.bones.length} ${part.bones.length === 1 ? "bone" : "bones"} · ${part.cycles} ${
            part.cycles === 1 ? "cycle" : "cycles"
          }`}
          caption={part.bones.join(", ")}
        />
      ))}
    </EditorPanelSection>
  );
}
