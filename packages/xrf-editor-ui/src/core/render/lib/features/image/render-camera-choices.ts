import { formatNumber } from "@xrf/format";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  toRenderSettings,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { TRenderCameraSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats the shutter, a share of the frame, as a shutter angle in degrees.
 */
export function formatCameraShutter(shutter: number): string {
  return `${formatNumber(shutter * 360, 0)}°`;
}

/**
 * Formats the longest blur as a percentage of the frame's height.
 */
export function formatCameraMotionLimit(limit: number): string {
  return `${formatNumber(limit * 100, 1)}% of the height`;
}

/**
 * Formats the aperture as an f-number.
 */
export function formatCameraFStop(fStop: number): string {
  return `f/${formatNumber(fStop, 1)}`;
}

/**
 * Formats the focus distance in metres.
 */
export function formatCameraFocusDistance(distance: number): string {
  return `${formatNumber(distance, distance < 10 ? 1 : 0)} m`;
}

/**
 * Formats the sensor's height in millimetres.
 */
export function formatCameraSensorHeight(height: number): string {
  return `${formatNumber(height, 0)} mm`;
}

/**
 * Formats a strength as a percentage.
 */
export function formatCameraStrength(strength: number): string {
  return `${formatNumber(strength * 100, 0)}%`;
}

/**
 * Formats a grain's size in pixels.
 */
export function formatCameraGrainSize(size: number): string {
  return `${formatNumber(size, 1)} px`;
}

/**
 * Creates the slider of a camera effect's value, inert while the effect is off.
 *
 * @param effect - Switch of the effect the value belongs to.
 */
function toCameraEffectSlider(
  effect: keyof TRenderCameraSettings,
  label: string,
  limits: IRenderLimits,
  format: (value: number) => string
): IRenderSliderSetting<TRenderCameraSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    format,
    isInert: (camera: TRenderCameraSettings) => !camera[effect],
    label,
    limits,
  };
}

/**
 * Control declarations of the camera settings.
 *
 * The bounds are narrower than the renderer's. A shutter open longer than the frame, or a blur past a tenth of it,
 * smears a turn into a wash. Past 200 m the far field is in focus at any aperture a level's view uses. Sensors range
 * from compact to medium format.
 */
export const RENDER_CAMERA_SETTINGS: TRenderSettings<TRenderCameraSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.camera,
  {
    aberrationStrength: {
      ...toCameraEffectSlider(
        "isAberrated",
        "Aberration strength",
        { max: 1, min: 0, step: 0.05 },
        formatCameraStrength
      ),
      entryLabel: "Strength",
    },
    fStop: toCameraEffectSlider("isDefocused", "Aperture", { max: 16, min: 1.4, step: 0.1 }, formatCameraFStop),
    focusDistance: toCameraEffectSlider(
      "isDefocused",
      "Focus",
      { max: 200, min: 0.5, step: 0.5 },
      formatCameraFocusDistance
    ),
    grainSize: {
      ...toCameraEffectSlider("isGrained", "Grain size", { max: 3, min: 1, step: 0.1 }, formatCameraGrainSize),
      entryLabel: "Size",
    },
    grainStrength: {
      ...toCameraEffectSlider("isGrained", "Grain strength", { max: 1, min: 0, step: 0.05 }, formatCameraStrength),
      entryLabel: "Strength",
    },
    isAberrated: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Chromatic aberration",
    },
    isDefocused: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Depth of field",
      note: "A pick in the viewer sets the focus.",
    },
    isGrained: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Film grain",
    },
    isMotionBlurred: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Motion blur",
    },
    isVignetted: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Vignette",
    },
    motionLimit: toCameraEffectSlider(
      "isMotionBlurred",
      "Longest blur",
      { max: 0.1, min: 0.01, step: 0.005 },
      formatCameraMotionLimit
    ),
    sensorHeight: toCameraEffectSlider("isDefocused", "Sensor", { max: 44, min: 8, step: 1 }, formatCameraSensorHeight),
    shutter: toCameraEffectSlider("isMotionBlurred", "Shutter", { max: 1, min: 0.05, step: 0.05 }, formatCameraShutter),
    vignetteStrength: {
      ...toCameraEffectSlider("isVignetted", "Vignette strength", { max: 1, min: 0, step: 0.05 }, formatCameraStrength),
      entryLabel: "Strength",
    },
  }
);
