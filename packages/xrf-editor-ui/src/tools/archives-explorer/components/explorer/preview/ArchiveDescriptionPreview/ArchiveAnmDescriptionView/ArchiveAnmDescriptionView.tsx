import { ArchiveAnmDescription } from "@xrf/ipc/types/xrf-editor-archives";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReadingColumn } from "@xrf/ui/layout/reading-column";
import { ReactElement } from "react";

import { ArchiveAnmChannelsSection } from "./ArchiveAnmChannelsSection";
import { ArchiveAnmMotionSection } from "./ArchiveAnmMotionSection";

interface IArchiveAnmDescriptionViewProps extends BaseComponentProps {
  description: ArchiveAnmDescription;
}

/**
 * Description of an object motion: its playing time and its channels.
 */
export function ArchiveAnmDescriptionView({
  "data-testid": dataTestId = "archive-anm-description-view",
  id,
  className,
  description,
}: IArchiveAnmDescriptionViewProps): ReactElement {
  return (
    <ReadingColumn data-testid={dataTestId} id={id} className={className}>
      <ArchiveAnmMotionSection description={description} />

      <ArchiveAnmChannelsSection channels={description.channels} />
    </ReadingColumn>
  );
}
