import { formatBytes } from "@xrf/format";
import { ArchiveChunkNode, ArchiveChunksDescription } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReadingColumn } from "@xrf/ui/layout/reading-column";
import { ReactElement } from "react";

import { ArchiveChunkNodeRow } from "./ArchiveChunkNodeRow";

interface IArchiveChunksDescriptionViewProps extends BaseComponentProps {
  description: ArchiveChunksDescription;
}

/**
 * Description of a file in an unknown format: the chunk container it is made of.
 */
export function ArchiveChunksDescriptionView({
  "data-testid": dataTestId = "archive-chunks-description-view",
  id,
  className,
  description,
}: IArchiveChunksDescriptionViewProps): ReactElement {
  const { chunks, nodes, depth, size } = description;

  return (
    <ReadingColumn data-testid={dataTestId} id={id} className={className}>
      <EditorPanelSection
        title={"Container"}
        caption={"No reader claims this format. What follows is the framing every X-Ray binary shares."}
      >
        <EditorPanelProperty
          isInline
          label={"Chunks"}
          value={`${nodes}`}
          caption={
            depth === 1
              ? "A flat sequence, none of whose payloads is itself a container"
              : `Nested ${depth} deep, counting every level`
          }
        />

        <EditorPanelProperty
          isInline
          label={"Size"}
          value={formatBytes(size)}
          caption={"Unpacked, and accounted for in full by the chunks below"}
        />
      </EditorPanelSection>

      <EditorPanelSection
        title={"Chunks"}
        caption={"Ids as the numbers they are; naming one would mean reading the format"}
      >
        {chunks.map((node: ArchiveChunkNode, index: number) => (
          <ArchiveChunkNodeRow key={`${index}-${node.id}`} node={node} />
        ))}
      </EditorPanelSection>
    </ReadingColumn>
  );
}
