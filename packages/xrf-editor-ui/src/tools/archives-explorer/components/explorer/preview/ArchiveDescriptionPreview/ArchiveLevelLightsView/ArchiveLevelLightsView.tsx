import { formatCount } from "@xrf/format";
import { ArchiveLevelLightsDescription, ArchiveLevelLightsGroup } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReadingColumn } from "@xrf/ui/layout/reading-column";
import { ReactElement } from "react";

import { formatLevelBounds } from "../ArchiveDescriptionPreview.utils";
import { describeGroupContents, describeGroupUse } from "./ArchiveLevelLightsView.utils";

interface IArchiveLevelLightsViewProps extends BaseComponentProps {
  description: ArchiveLevelLightsDescription;
}

/**
 * A level's compiled lights: what the compiler left behind, and the part of it the runtime takes.
 */
export function ArchiveLevelLightsView({
  "data-testid": dataTestId = "archive-level-lights-view",
  id,
  className,
  description,
}: IArchiveLevelLightsViewProps): ReactElement {
  const { groups } = description;

  return (
    <ReadingColumn data-testid={dataTestId} id={id} className={className}>
      <EditorPanelSection title={"Compiled lights"}>
        <EditorPanelProperty
          isInline
          label={"Lights"}
          value={formatCount(description.lights)}
          caption={"Everything the compiler wrote, across every chunk of the file"}
        />

        <EditorPanelProperty
          isInline
          label={"Reaching the runtime"}
          value={formatCount(description.used)}
          caption={"The point lights of the header chunk, which is the only one CLight_DB::LoadHemi opens"}
        />

        <EditorPanelProperty
          isInline
          label={"Covers"}
          value={formatLevelBounds(description.bounds)}
          caption={"Width, height and depth of where the lights stand"}
        />
      </EditorPanelSection>

      <EditorPanelSection
        title={`Chunks (${groups.length})`}
        caption={"In the order the compiler wrote them, each under the id it wrote it as"}
      >
        {groups.map((group: ArchiveLevelLightsGroup) => (
          <EditorPanelProperty
            isInline
            key={group.id}
            label={`Chunk ${group.id}`}
            value={describeGroupContents(group)}
            caption={describeGroupUse(group)}
          />
        ))}
      </EditorPanelSection>
    </ReadingColumn>
  );
}
