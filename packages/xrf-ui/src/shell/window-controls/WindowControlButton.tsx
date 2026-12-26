import { ReactElement, ReactNode } from "react";

import { ButtonBase } from "#/button";
import { LAYOUT } from "#/theme";

/**
 * Hover colour of the close button, the same red in both schemes as on Windows.
 */
const CLOSE_HOVER: string = "#c42b1c";
const CLOSE_ACTIVE: string = "#b7291b";

interface IWindowControlButtonProps {
  label: string;
  /** Whether the button closes the window, which gives it the red hover colour. */
  isDanger?: boolean;
  children: ReactNode;
  onClick: () => void;
}

export function WindowControlButton({ label, isDanger, children, onClick }: IWindowControlButtonProps): ReactElement {
  return (
    <ButtonBase
      aria-label={label}
      disableRipple={true}
      sx={{
        width: LAYOUT.windowControlWidth,
        height: LAYOUT.windowControlHeight,
        flexShrink: 0,
        color: "text.primary",
        // A caption button must light up at once, because easing makes the window feel slow.
        transition: "none",
        "&:hover": {
          backgroundColor: isDanger ? CLOSE_HOVER : "action.hover",
          color: isDanger ? "#ffffff" : "text.primary",
        },
        "&:active": {
          backgroundColor: isDanger ? CLOSE_ACTIVE : "action.selected",
        },
        // The buttons have no border, so keyboard focus needs a visible style of its own.
        "&:focus-visible": {
          outline: 1,
          outlineStyle: "solid",
          outlineColor: "primary.main",
          outlineOffset: -2,
        },
      }}
      onClick={onClick}
    >
      {children}
    </ButtonBase>
  );
}
