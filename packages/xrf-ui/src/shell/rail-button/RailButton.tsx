import { ReactElement, ReactNode, useId } from "react";

import { IconButton } from "#/button";
import { Tooltip } from "#/overlay";
import { svgIconClasses, useTheme } from "#/theme/styles";
import { getControlStateSx } from "#/theme/sx";

import { RAIL_BUTTON_SX } from "./RailButton.styles";

interface IRailButtonProps {
  isSelected?: boolean;
  isDisabled?: boolean;
  /** Stable accessible name, regardless of the button's current state. */
  label: string;
  /** Tooltip text, the label by default; give the reason here when the button is disabled. */
  description?: string;
  tooltipPlacement?: "left" | "right";
  icon: ReactNode;
  appearance?: "gradient" | "primary" | "secondary";
  onClick: () => void;
}

/**
 * Button of either shell rail, with the shared gradient and an optional selected state.
 */
export function RailButton({
  isSelected,
  isDisabled,
  label,
  description = label,
  tooltipPlacement = "right",
  icon,
  appearance = "gradient",
  onClick,
}: IRailButtonProps): ReactElement {
  const gradientId: string = useId();
  const theme = useTheme();

  const palette = (theme.vars ?? theme).palette;
  const isGradient: boolean = appearance === "gradient";

  return (
    <Tooltip describeChild title={description} placement={tooltipPlacement}>
      <span>
        <IconButton
          aria-label={label}
          aria-pressed={isSelected}
          disabled={isDisabled}
          style={{ fill: isDisabled || isSelected || !isGradient ? "currentColor" : `url("#${gradientId}")` }}
          sx={[
            RAIL_BUTTON_SX,
            getControlStateSx(Boolean(isSelected)),
            {
              [`& .${svgIconClasses.root}`]: { fill: "inherit" },
              ...(isGradient ? {} : { color: `${appearance}.main`, backgroundImage: "none" }),
            },
          ]}
          onClick={onClick}
        >
          {isGradient ? (
            <svg aria-hidden={true} width={0} height={0} focusable={false}>
              <defs>
                <linearGradient id={gradientId} x1={"0%"} y1={"0%"} x2={"100%"} y2={"0%"}>
                  <stop offset={"0%"} stopColor={palette.primary.main} />
                  <stop offset={"100%"} stopColor={palette.secondary.main} />
                </linearGradient>
              </defs>
            </svg>
          ) : null}

          {icon}
        </IconButton>
      </span>
    </Tooltip>
  );
}
