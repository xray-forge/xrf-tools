import { iconButtonClasses } from "#/button";
import { SystemStyleObject, Theme } from "#/theme/styles";

/**
 * Returns the styles of a compact control when idle, active or disabled.
 */
export function getControlStateSx(isActive: boolean): SystemStyleObject<Theme> {
  return {
    color: isActive ? "primary.main" : "text.primary",
    backgroundColor: "transparent",
    [`&:hover:not(.${iconButtonClasses.disabled})`]: {
      backgroundColor: "action.hover",
    },
    // These controls have no border, so the ring is the only mark of keyboard focus.
    "&:focus-visible": {
      outline: 1,
      outlineStyle: "solid",
      outlineColor: "primary.main",
      outlineOffset: -2,
    },
    // Disabled outranks active, so an unusable control does not look switched on.
    [`&.${iconButtonClasses.disabled}`]: {
      color: "action.disabled",
      backgroundColor: "transparent",
    },
  };
}
