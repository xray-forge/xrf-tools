import { clamp, wrap } from "@xrf/math";

import { IRenderLighting, RENDER_LIGHTING_LIMITS } from "@/core/render/lib/lighting/render-lighting";

/**
 * Default light of a texture's body: the engine's noon, from the upper right.
 */
export const DEFAULT_TEXTURE_LIGHTING: IRenderLighting = {
  ambientColor: 0xffffff,
  ambientIntensity: 1,
  sunAzimuth: 45,
  sunColor: 0xffffff,
  sunElevation: 36,
  sunIntensity: 1,
};

/**
 * Swing of the light for a drag across the whole viewport, in degrees.
 */
export const TEXTURE_LIGHT_DRAG_SPEED: number = 180;

/**
 * Highest elevation a drag reaches, in degrees, since light from the zenith hides a bumped surface's relief.
 */
export const TEXTURE_LIGHT_ELEVATION_LIMIT: number = 87;

/**
 * Swings the light by a drag across the viewport, wrapping the azimuth and clamping the elevation.
 *
 * @param lighting - Current light.
 * @param deltaX - Horizontal movement in pixels.
 * @param deltaY - Vertical movement in pixels.
 * @param width - Viewport width in pixels.
 * @param height - Viewport height in pixels.
 * @returns The light after the drag.
 */
export function dragTextureLighting(
  lighting: IRenderLighting,
  deltaX: number,
  deltaY: number,
  width: number,
  height: number
): IRenderLighting {
  const { sunAzimuth, sunElevation } = RENDER_LIGHTING_LIMITS;
  const azimuth: number = lighting.sunAzimuth + (deltaX / (width || 1)) * TEXTURE_LIGHT_DRAG_SPEED;
  const elevation: number = lighting.sunElevation - (deltaY / (height || 1)) * TEXTURE_LIGHT_DRAG_SPEED;
  const turn: number = sunAzimuth.max - sunAzimuth.min;

  return {
    ...lighting,
    sunAzimuth: wrap(azimuth - sunAzimuth.min, turn) + sunAzimuth.min,
    sunElevation: clamp(elevation, sunElevation.min, TEXTURE_LIGHT_ELEVATION_LIMIT),
  };
}
