import { ETextureEncodingFormat } from "@xrf/ipc/types/xrf-texture";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

/**
 * Choices of settling frames per tile, fewest first.
 */
export const LEVEL_CAPTURE_SETTLE_FRAMES: ReadonlyArray<number> = [8, 16, 32, 64];

/**
 * Largest texture side that every GPU supports, wgpu's default limit; a supersampled tile must fit in it.
 */
export const LEVEL_CAPTURE_DRAWN_MOST: number = 8192;

/**
 * DDS formats of a map export, the default first.
 */
export const LEVEL_CAPTURE_DDS_FORMATS: ReadonlyArray<IChoiceFormRowOption<ETextureEncodingFormat>> = [
  { value: ETextureEncodingFormat.BC7, label: "BC7" },
  { value: ETextureEncodingFormat.BC3, label: "BC3" },
  { value: ETextureEncodingFormat.BC1, label: "BC1" },
  { value: ETextureEncodingFormat.RGBA8, label: "RGBA8" },
];
