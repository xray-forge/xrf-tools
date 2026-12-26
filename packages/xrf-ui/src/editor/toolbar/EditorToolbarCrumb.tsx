import { ReactElement } from "react";

import { Tooltip } from "#/overlay";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditorToolbarCrumbProps {
  label: string;
  isDisabled?: boolean;
  /** Accessible name, when the label does not say what a click does. */
  accessibleName?: string;
  /** Tooltip describing a click; ignored without `onClick`. */
  hint?: string;
  onClick?: () => void;
}

/**
 * Segment of the caption's breadcrumb, a button when it has `onClick`.
 */
export function EditorToolbarCrumb({
  isDisabled,
  label,
  accessibleName,
  hint,
  onClick,
}: IEditorToolbarCrumbProps): ReactElement {
  if (!onClick) {
    return (
      <Typography className={"shrink-0 font-semibold"} variant={"subtitle2"} noWrap={true}>
        {label}
      </Typography>
    );
  }

  const crumb: ReactElement = (
    <Typography
      aria-label={accessibleName}
      noWrap={true}
      component={"button"}
      disabled={isDisabled}
      variant={"subtitle2"}
      className={cn(
        "shrink-0 appearance-none rounded-control border-0 bg-transparent px-1.25 py-0.5 font-semibold",
        "focus-visible:text-text-primary focus-visible:outline-1 focus-visible:outline-offset-1 focus-visible:outline-primary",
        isDisabled
          ? "cursor-default text-text-disabled"
          : "cursor-pointer text-text-secondary hover:bg-action-hover hover:text-text-primary"
      )}
      onClick={onClick}
    >
      {label}
    </Typography>
  );

  return hint ? (
    <Tooltip describeChild title={hint}>
      <span>{crumb}</span>
    </Tooltip>
  ) : (
    crumb
  );
}
