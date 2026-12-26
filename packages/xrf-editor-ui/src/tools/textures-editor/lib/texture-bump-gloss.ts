import { TextureBumpGloss } from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";

/**
 * Initial gloss level of the bump panel, well above the backend's minimum so a new surface is not matte by accident.
 */
export const DEFAULT_GLOSS_POWER: number = 0.5;

/**
 * Creates the gloss source of a bump generation from the panel's fields.
 *
 * @param isFromHeight - Whether the gloss is read from the height map's alpha.
 * @param mask - Path of a gloss mask, or null for none.
 * @param level - Level of the whole surface, used when there is neither.
 */
export function toBumpGloss(isFromHeight: boolean, mask: Nullable<string>, level: number): TextureBumpGloss {
  if (isFromHeight) {
    return { kind: "heightAlpha" };
  }

  return mask ? { kind: "mask", path: mask } : { kind: "constant", level };
}
