import { IRenderLighting } from "@/core/render/lib/lighting/render-lighting";

/**
 * Default lighting of a model.
 *
 * It is bright because the game's albedo is dark by design. The sun stands off axis on the camera's side, so the framed
 * face is lit and its shape shows.
 */
export const DEFAULT_VISUAL_LIGHTING: IRenderLighting = {
  ambientColor: 0xffffff,
  ambientIntensity: 1,
  sunAzimuth: 143,
  sunColor: 0xffffff,
  sunElevation: 45,
  sunIntensity: 1,
};
