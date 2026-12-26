import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { InfoOutlinedIcon } from "#/icons/info-outlined";
import { WarningAmberIcon } from "#/icons/warning-amber";
import { cn } from "#/theme";

export interface IEditorPopoverNoteProps extends BaseComponentProps {
  /**
   * Information about the rows near it, or a warning that they will not have their apparent effect, such as a value the
   * engine cannot reach. Use an `Alert` for an error that stops the work.
   */
  tone?: "info" | "warning";
  children: ReactNode;
}

/**
 * Note among the rows of a toolbar popover or a panel, drawn as a tinted inset.
 */
export function EditorPopoverNote({
  "data-testid": dataTestId = "editor-popover-note",
  id,
  className,
  tone = "info",
  children,
}: IEditorPopoverNoteProps): ReactElement {
  const isWarning: boolean = tone === "warning";
  const Icon: typeof InfoOutlinedIcon = isWarning ? WarningAmberIcon : InfoOutlinedIcon;

  return (
    <p
      data-testid={dataTestId}
      id={id}
      className={cn(
        "my-1 flex gap-1.5 rounded-control px-2 py-1.5 text-xs leading-snug",
        isWarning ? "bg-warning/10 text-warning" : "bg-action-hover text-text-secondary",
        className
      )}
    >
      <Icon aria-hidden={true} className={"mt-px shrink-0 text-sm"} />
      <span className={"min-w-0 wrap-anywhere"}>{children}</span>
    </p>
  );
}
