import { RenderAssetLighting } from "@xrf/ipc/types/xrf-renderer-contract";
import { toRawColor } from "@xrf/math";

/**
 * Light of a preview, chosen in the viewer and not stored in any X-Ray file.
 */
export interface IRenderLighting {
  /** Sun elevation above the horizon in degrees; `90` is overhead. */
  sunElevation: number;
  /** Sun azimuth around the vertical axis in degrees; `0` looks along the scene's `+z`. */
  sunAzimuth: number;
  /** Strength of the directional light, a multiplier of its colour. */
  sunIntensity: number;
  /** Hex colour of the directional light. */
  sunColor: number;
  /** Strength of the uniform light that reaches every surface. */
  ambientIntensity: number;
  /** Hex colour of the ambient light. */
  ambientColor: number;
}

/**
 * Slider bounds of the lighting values.
 */
export const RENDER_LIGHTING_LIMITS = {
  ambientIntensity: { max: 4, min: 0, step: 0.05 },
  sunAzimuth: { max: 180, min: -180, step: 1 },
  sunElevation: { max: 90, min: -15, step: 1 },
  sunIntensity: { max: 6, min: 0, step: 0.05 },
} as const;

/**
 * Returns whether two preview lights have the same values.
 */
export function isSameRenderLighting(lighting: IRenderLighting, other: IRenderLighting): boolean {
  return (Object.keys(lighting) as Array<keyof IRenderLighting>).every(
    (key: keyof IRenderLighting) => lighting[key] === other[key]
  );
}

/**
 * Converts a preview's light to the one a native viewport lights an asset with.
 */
export function toNativeAssetLighting(lighting: IRenderLighting): RenderAssetLighting {
  return {
    ambientColor: toRawColor(lighting.ambientColor),
    ambientIntensity: lighting.ambientIntensity,
    sunAzimuth: lighting.sunAzimuth,
    sunColor: toRawColor(lighting.sunColor),
    sunElevation: lighting.sunElevation,
    sunIntensity: lighting.sunIntensity,
  };
}
