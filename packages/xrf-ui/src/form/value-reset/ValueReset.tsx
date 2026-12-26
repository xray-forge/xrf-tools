import { ReactElement } from "react";

import { IconButton } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { RestartAltIcon } from "#/icons/restart-alt";
import { Tooltip } from "#/overlay";
import { SLIDER_REFERENCE } from "#/theme";

export interface IValueResetProps extends BaseComponentProps {
  /** Tooltip and accessible name, saying what the value returns to. */
  label: string;
  isDisabled?: boolean;
  onReset: () => void;
}

/**
 * Small button that resets one value; render it only while the value differs from its reset target.
 */
export function ValueReset({
  "data-testid": dataTestId = "value-reset",
  id,
  className,
  label,
  isDisabled = false,
  onReset,
}: IValueResetProps): ReactElement {
  return (
    <Tooltip title={label}>
      <span className={"inline-flex"}>
        <IconButton
          data-testid={dataTestId}
          id={id}
          className={className}
          size={"small"}
          aria-label={label}
          disabled={isDisabled}
          sx={{ padding: `${SLIDER_REFERENCE.resetPadding}px` }}
          onClick={onReset}
        >
          <RestartAltIcon sx={{ fontSize: SLIDER_REFERENCE.resetIconSize }} />
        </IconButton>
      </span>
    </Tooltip>
  );
}
