import { ReactElement } from "react";

import { IconButton } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { RestartAltIcon } from "#/icons/restart-alt";
import { Tooltip } from "#/overlay";
import { SLIDER_REFERENCE } from "#/theme";

export interface IValueResetProps extends BaseComponentProps {
  /** What the value goes back to, the tooltip and the button's name. */
  label: string;
  isDisabled?: boolean;
  onReset: () => void;
}

/**
 * Sets one value back, small enough to stand in its row. Its owner draws it only while the value has left what it goes
 * back to.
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
