import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditorPanelEmptyProps extends BaseComponentProps {
  /** Statement of what is absent and how it would appear. */
  label: string;
}

/**
 * Message that explains why a panel has no content.
 */
export function EditorPanelEmpty({
  "data-testid": dataTestId = "editor-panel-empty",
  id,
  className,
  label,
}: IEditorPanelEmptyProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("p-panel-content", className)}>
      <Typography className={"leading-panel text-text-secondary"} variant={"body2"}>
        {label}
      </Typography>
    </div>
  );
}
