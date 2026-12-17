import { VIEWPORT } from "@xrf/ui/theme";

/** What a picture with alpha is judged against. */
export enum EPictureBackdrop {
  DARK = "dark",
  GREY = "grey",
  LIGHT = "light",
  CHECKERBOARD = "checkerboard",
}

/** The plain backdrops' colours; the checkerboard has two of its own. */
export const PICTURE_BACKDROP_COLORS: Record<Exclude<EPictureBackdrop, EPictureBackdrop.CHECKERBOARD>, string> = {
  [EPictureBackdrop.DARK]: VIEWPORT.backdrop,
  [EPictureBackdrop.GREY]: VIEWPORT.backdropGrey,
  [EPictureBackdrop.LIGHT]: VIEWPORT.backdropLight,
};

/**
 * @param stored - What was stored for a backdrop.
 * @returns The backdrop, the dark one for none of them.
 */
export function toPictureBackdrop(stored: unknown): EPictureBackdrop {
  return (
    Object.values(EPictureBackdrop).find((backdrop: EPictureBackdrop) => backdrop === stored) ?? EPictureBackdrop.DARK
  );
}
