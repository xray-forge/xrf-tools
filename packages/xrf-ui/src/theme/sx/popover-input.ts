import { inputBaseClasses, outlinedInputClasses } from "#/input";
import { POPOVER } from "#/theme";
import { SystemStyleObject, Theme } from "#/theme/styles";

const LINE_HEIGHT: number = POPOVER.inputHeight - POPOVER.inputPaddingY * 2;
/**
 * Padding in pixels, since a bare number in `sx` counts theme spacing units.
 */
const PADDING_Y: string = `${POPOVER.inputPaddingY}px`;

/**
 * Styles of a small outlined field in a popover row, applied to the field's root: a `Select`, or the `input` slot of an
 * `Autocomplete`.
 *
 * The tripled `&` outranks the theme's small height and the autocomplete's own padding.
 */
export const POPOVER_INPUT_SX: SystemStyleObject<Theme> = {
  "&&&": {
    fontSize: "0.75rem",
  },
  [`&&&.${inputBaseClasses.sizeSmall}`]: {
    paddingTop: 0,
    paddingBottom: 0,
  },
  [`&&&.${inputBaseClasses.sizeSmall} .${outlinedInputClasses.input}`]: {
    height: LINE_HEIGHT,
    minHeight: LINE_HEIGHT,
    paddingTop: PADDING_Y,
    paddingBottom: PADDING_Y,
  },
};
