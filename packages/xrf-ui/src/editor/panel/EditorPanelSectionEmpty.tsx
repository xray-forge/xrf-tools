import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditorPanelSectionEmptyProps extends BaseComponentProps {
  /** Statement of what the section lacks and why, such as none in the file. */
  label: string;
}

/**
 * Message that explains why a panel's section is empty, without padding because the section has its own.
 */
export function EditorPanelSectionEmpty({
  "data-testid": dataTestId = "editor-panel-section-empty",
  id,
  className,
  label,
}: IEditorPanelSectionEmptyProps): ReactElement {
  return (
    <Typography
      data-testid={dataTestId}
      id={id}
      className={cn("block leading-panel text-text-secondary", className)}
      variant={"body2"}
    >
      {label}
    </Typography>
  );
}
