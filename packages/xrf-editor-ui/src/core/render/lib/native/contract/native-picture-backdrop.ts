import { RenderAssetPreview } from "@xrf/ipc/types/xrf-renderer-contract";
import { parseHexColor, toRawColor } from "@xrf/math";
import { VIEWPORT } from "@xrf/ui/theme";

import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";

/**
 * Converts a picture's backdrop to a native viewport's.
 *
 * @param backdrop - Backdrop behind the picture.
 * @param pixelRatio - Device pixels per CSS pixel, which scales the checkerboard's squares.
 */
export function toNativePictureBackdrop(
  backdrop: EPictureBackdrop,
  pixelRatio: number
): Pick<RenderAssetPreview, "backdrop" | "backdropCheckerboard"> {
  if (backdrop !== EPictureBackdrop.CHECKERBOARD) {
    return { backdrop: toRawColor(parseHexColor(PICTURE_BACKDROP_COLORS[backdrop])), backdropCheckerboard: null };
  }

  return {
    backdrop: toRawColor(parseHexColor(VIEWPORT.checkerboardDark)),
    backdropCheckerboard: {
      color: toRawColor(parseHexColor(VIEWPORT.checkerboardLight)),
      size: VIEWPORT.checkerboardSquare * pixelRatio,
    },
  };
}
