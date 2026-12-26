import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";

/**
 * Location of an open session on disk.
 */
export interface IEditorLocation {
  /** Directory, installation root or archive the session was opened on. */
  path: string;
}

interface IEditorToolbarLocationProps extends BaseComponentProps {
  location: IEditorLocation;
}

/**
 * Location of the open session, as the toolbar's last crumb with the full path in its tooltip.
 *
 * The toolbar truncates it from the left, since the end of a path identifies the place.
 */
export function EditorToolbarLocation({
  "data-testid": dataTestId = "editor-toolbar-location",
  id,
  className,
  location,
}: IEditorToolbarLocationProps): ReactElement {
  return (
    <Tooltip title={location.path}>
      <span data-testid={dataTestId} id={id} className={cn("font-monospace", className)}>
        {location.path}
      </span>
    </Tooltip>
  );
}
