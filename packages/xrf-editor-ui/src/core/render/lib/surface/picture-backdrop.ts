import { VIEWPORT } from "@xrf/ui/theme";

/**
 * Backdrop behind a picture with alpha.
 */
export enum EPictureBackdrop {
  DARK = "dark",
  GREY = "grey",
  LIGHT = "light",
  CHECKERBOARD = "checkerboard",
}

/**
 * Colours of the plain backdrops; the checkerboard uses two others.
 */
export const PICTURE_BACKDROP_COLORS: Record<Exclude<EPictureBackdrop, EPictureBackdrop.CHECKERBOARD>, string> = {
  [EPictureBackdrop.DARK]: VIEWPORT.backdrop,
  [EPictureBackdrop.GREY]: VIEWPORT.backdropGrey,
  [EPictureBackdrop.LIGHT]: VIEWPORT.backdropLight,
};

/**
 * Parses a stored backdrop, or returns the dark one when it is not valid.
 */
export function toPictureBackdrop(stored: unknown): EPictureBackdrop {
  return (
    Object.values(EPictureBackdrop).find((backdrop: EPictureBackdrop) => backdrop === stored) ?? EPictureBackdrop.DARK
  );
}
