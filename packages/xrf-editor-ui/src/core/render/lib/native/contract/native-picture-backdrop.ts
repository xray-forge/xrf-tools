import { RenderAssetPreview } from "@xrf/ipc/types/xrf-renderer-contract";
import { parseHexColor, toRawColor } from "@xrf/math";
import { VIEWPORT } from "@xrf/ui/theme";

import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";

/**
 * @param backdrop - What the picture is judged against.
 * @param pixelRatio - Device pixels a css pixel, which the checkerboard's squares are measured in.
 * @returns The same as a native viewport's backdrop.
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
