import { ReactElement, ReactNode } from "react";

import { EditorIconAction } from "#/editor/icon-action";
import { BaseComponentProps } from "#/element-types";
import { RestartAltIcon } from "#/icons/restart-alt";
import { cn } from "#/theme";
import { Typography } from "#/typography";

export interface IEditorPopoverContentProps extends BaseComponentProps {
  /** Heading of the popover. */
  label: string;
  /** Whether the popover takes the wider width, for rows of several named choices. */
  isWide?: boolean;
  /** Resets every section, from a button in the heading; omit it while nothing differs from the default. */
  onReset?: () => void;
  /** Tooltip of the reset button, naming the values it restores. */
  resetLabel?: string;
  children: ReactNode;
}

/**
 * Content of a toolbar popover under its heading, at one of two shared widths so rows line up between popovers.
 */
export function EditorPopoverContent({
  "data-testid": dataTestId = "editor-popover-content",
  id,
  className,
  label,
  isWide = false,
  onReset,
  resetLabel = "Reset",
  children,
}: IEditorPopoverContentProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("flex flex-col gap-1 px-3 pt-1 pb-3", isWide ? "w-popover-wide" : "w-popover", className)}
    >
      <div className={"flex min-h-8 items-center justify-between gap-1"}>
        <Typography className={"text-text-secondary"} variant={"overline"}>
          {label}
        </Typography>

        {onReset ? (
          <EditorIconAction
            label={`${label}: ${resetLabel}`}
            description={resetLabel}
            icon={<RestartAltIcon />}
            onClick={onReset}
          />
        ) : null}
      </div>

      {children}
    </div>
  );
}
