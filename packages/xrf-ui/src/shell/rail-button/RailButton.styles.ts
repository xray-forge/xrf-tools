import { LAYOUT } from "#/theme";
import { svgIconClasses, SystemStyleObject, Theme } from "#/theme/styles";

/**
 * Metrics shared by rail buttons; state and feedback styles come from `getControlStateSx`.
 */
export const RAIL_BUTTON_SX: SystemStyleObject<Theme> = {
  width: LAYOUT.railButtonSize,
  height: LAYOUT.railButtonSize,
  padding: 0,
  borderRadius: 1,
  [`& .${svgIconClasses.root}`]: { fontSize: LAYOUT.railButtonIconSize },
};
