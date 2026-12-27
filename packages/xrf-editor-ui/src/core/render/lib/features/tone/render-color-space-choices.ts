import { ERenderColorSpace, ERenderLightLevel, RenderColorSpace } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { RENDER_DISPLAY_TRANSFORM_OPTIONS } from "@/core/render/lib/features/tone/render-display-transform-choices";
import { RENDER_TONEMAP_MODE_OPTIONS } from "@/core/render/lib/features/tone/render-exposure-choices";
import { formatSunTint, RENDER_LIGHT_LEVEL_OPTIONS } from "@/core/render/lib/features/tone/render-light-level-choices";
import { TRenderLightSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Options of the colour space.
 */
export const RENDER_COLOR_SPACE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderColorSpace>> = [
  { label: "Gamma", value: ERenderColorSpace.GAMMA },
  { label: "Linear", value: ERenderColorSpace.LINEAR },
];

/**
 * Returns whether lighting is in gamma, which has no light levels, display transform or grading.
 */
function isGammaLight(light: TRenderLightSettings): boolean {
  return light.colorSpace !== ERenderColorSpace.LINEAR;
}

/**
 * Control declarations of the light and display settings.
 *
 * Every light level is offered; a surface narrows them outside dev mode.
 */
export const RENDER_LIGHT_SETTINGS: TRenderSettings<TRenderLightSettings> = toRenderSettings(RENDER_FEATURE_SCHEMA, {
  colorSpace: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "Space",
    label: "Colour space",
    options: RENDER_COLOR_SPACE_OPTIONS,
  },
  displayTransform: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "Transform",
    isInert: isGammaLight,
    label: "Display transform",
    options: RENDER_DISPLAY_TRANSFORM_OPTIONS,
  },
  lightLevel: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "Levels",
    isInert: isGammaLight,
    label: "Light levels",
    options: RENDER_LIGHT_LEVEL_OPTIONS,
  },
  sunTint: {
    control: ERenderSettingControl.SLIDER,
    format: formatSunTint,
    isInert: (light: TRenderLightSettings) => isGammaLight(light) || light.lightLevel !== ERenderLightLevel.PHYSICAL,
    label: "Sun tint",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.sunTint, 0.05),
  },
  tonemap: {
    control: ERenderSettingControl.CHOICE,
    isInert: (light: TRenderLightSettings) => !isGammaLight(light),
    label: "Tonemap",
    options: RENDER_TONEMAP_MODE_OPTIONS,
  },
});
