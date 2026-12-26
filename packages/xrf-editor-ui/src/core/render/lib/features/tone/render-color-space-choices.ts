import { ERenderColorSpace, ERenderLightLevel, RenderColorSpace } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import {
  explainRenderDisplayTransform,
  RENDER_DISPLAY_TRANSFORM_OPTIONS,
} from "@/core/render/lib/features/tone/render-display-transform-choices";
import {
  explainRenderTonemapMode,
  RENDER_TONEMAP_MODE_OPTIONS,
} from "@/core/render/lib/features/tone/render-exposure-choices";
import {
  explainRenderLightLevel,
  formatSunTint,
  RENDER_LIGHT_LEVEL_OPTIONS,
} from "@/core/render/lib/features/tone/render-light-level-choices";
import { TRenderLightSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_COLOR_SPACE_DESCRIPTIONS: Readonly<Record<RenderColorSpace, string>> = {
  [ERenderColorSpace.GAMMA]: "Lights textures and colours as the stored display values they are, as the game does.",
  [ERenderColorSpace.LINEAR]:
    "Lights in linear light: textures, the weather's and the lights' colours decoded first, the frame encoded for " +
    "the display once it is tonemapped. In development: its light ratios and tonemap are not yet calibrated.",
};

/**
 * Describes a colour space.
 */
export function explainRenderColorSpace(space: RenderColorSpace): string {
  return RENDER_COLOR_SPACE_DESCRIPTIONS[space];
}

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
export const RENDER_LIGHT_SETTINGS: TRenderSettings<TRenderLightSettings> = {
  colorSpace: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "Space",
    explain: explainRenderColorSpace,
    label: "Colour space",
    options: RENDER_COLOR_SPACE_OPTIONS,
  },
  displayTransform: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "Transform",
    explain: explainRenderDisplayTransform,
    isInert: isGammaLight,
    label: "Display transform",
    options: RENDER_DISPLAY_TRANSFORM_OPTIONS,
  },
  lightLevel: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "Levels",
    explain: explainRenderLightLevel,
    isInert: isGammaLight,
    label: "Light levels",
    options: RENDER_LIGHT_LEVEL_OPTIONS,
  },
  sunTint: {
    control: ERenderSettingControl.SLIDER,
    description: "How much of the weather's own sun colour the real-world light levels keep in the sun's.",
    format: formatSunTint,
    isInert: (light: TRenderLightSettings) => isGammaLight(light) || light.lightLevel !== ERenderLightLevel.PHYSICAL,
    label: "Sun tint",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.sunTint, 0.05),
  },
  tonemap: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderTonemapMode,
    isInert: (light: TRenderLightSettings) => !isGammaLight(light),
    label: "Tonemap",
    options: RENDER_TONEMAP_MODE_OPTIONS,
  },
};
