import { ArchiveDescribeScope, ArchiveReference } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { describeReferenceStatus } from "./ArchiveDescriptionPreview.utils";
import { ArchiveDescriptionReferenceLink } from "./ArchiveDescriptionReferenceLink";

interface IArchiveDescriptionReferenceProps extends BaseComponentProps {
  label: string;
  reference: ArchiveReference;
  scope: ArchiveDescribeScope;
}

/**
 * Labelled line with a file that a description names, and the result of its lookup.
 */
export function ArchiveDescriptionReference({
  "data-testid": dataTestId = "archive-description-reference",
  id,
  className,
  label,
  reference,
  scope,
}: IArchiveDescriptionReferenceProps): ReactElement {
  return (
    <EditorPanelProperty
      isInline
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      isMonospace
      value={<ArchiveDescriptionReferenceLink reference={reference} />}
      caption={describeReferenceStatus(reference, scope)}
    />
  );
}
