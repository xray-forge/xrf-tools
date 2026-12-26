import { ArchiveAnimationChannel, ArchivePpeColorMap } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ArchiveAnimationChannelRow } from "../ArchiveAnimationChannelRow";

interface IArchivePpeValuesSectionProps extends BaseComponentProps {
  values: Array<ArchiveAnimationChannel>;
  /** Colour grading, whose influence is listed with the scalars, or null below version 2. */
  colorMap: Nullable<ArchivePpeColorMap>;
}

/**
 * Section with the scalar parameters of an effect, in file order.
 */
export function ArchivePpeValuesSection({
  "data-testid": dataTestId = "archive-ppe-values-section",
  id,
  className,
  values,
  colorMap,
}: IArchivePpeValuesSectionProps): ReactElement {
  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Parameters"}
      caption={"Every effect stores all of them; a shipped one keys three or four"}
    >
      {values.map((channel: ArchiveAnimationChannel) => (
        <ArchiveAnimationChannelRow key={channel.name} channel={channel} />
      ))}

      {colorMap ? <ArchiveAnimationChannelRow channel={colorMap.influence} /> : null}
    </EditorPanelSection>
  );
}
