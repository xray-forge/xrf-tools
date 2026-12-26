import { ArchiveOmfDescription } from "@xrf/ipc/types/xrf-editor-archives";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReadingColumn } from "@xrf/ui/layout/reading-column";
import { ReactElement } from "react";

import { ArchiveOmfBankSection } from "./ArchiveOmfBankSection";
import { ArchiveOmfMotionsSection } from "./ArchiveOmfMotionsSection";
import { ArchiveOmfPartitionSection } from "./ArchiveOmfPartitionSection";

interface IArchiveOmfDescriptionViewProps extends BaseComponentProps {
  description: ArchiveOmfDescription;
}

/**
 * Description of a motion bank: its totals, its partition and its motions.
 */
export function ArchiveOmfDescriptionView({
  "data-testid": dataTestId = "archive-omf-description-view",
  id,
  className,
  description,
}: IArchiveOmfDescriptionViewProps): ReactElement {
  return (
    <ReadingColumn data-testid={dataTestId} id={id} className={className}>
      <ArchiveOmfBankSection bank={description.bank} parts={description.parts.length} />

      <ArchiveOmfPartitionSection parts={description.parts} />

      <ArchiveOmfMotionsSection motions={description.motions} />
    </ReadingColumn>
  );
}
