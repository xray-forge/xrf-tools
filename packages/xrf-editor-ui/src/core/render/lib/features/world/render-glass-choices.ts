import { formatNumber } from "@xrf/format";
import { ERenderGlassMode, RenderGlassMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderGlassSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_GLASS_MODE_DESCRIPTIONS: Readonly<Record<RenderGlassMode, string>> = {
  [ERenderGlassMode.BLENDED]: "Blends glass over what is behind it, mixed toward the sky's cube, as the game does.",
  [ERenderGlassMode.REFRACTIVE]:
    "Refracts what is behind the glass, blurred where it is dirty, and reflects the sky and the sun's highlight.",
};

/**
 * @param mode - A glass mode.
 * @returns What it does, in a sentence.
 */
export function explainRenderGlassMode(mode: RenderGlassMode): string {
  return RENDER_GLASS_MODE_DESCRIPTIONS[mode];
}

/** The glass modes, in the order they are offered. */
export const RENDER_GLASS_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderGlassMode>> = [
  { label: "Blended", value: ERenderGlassMode.BLENDED },
  { label: "Refractive", value: ERenderGlassMode.REFRACTIVE },
];

/** @returns One of the refractive glass's strengths. */
export function formatGlassStrength(strength: number): string {
  return formatNumber(strength, 2);
}

/** How each glass setting is set, in the settings and the Reflections popover alike. */
export const RENDER_GLASS_SETTINGS: TRenderSettings<TRenderGlassSettings> = {
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderGlassMode,
    label: "Mode",
    options: RENDER_GLASS_MODE_OPTIONS,
  },
  refraction: {
    control: ERenderSettingControl.SLIDER,
    description: "How far the glass bends what is behind it: 1 as designed, 0 flat.",
    format: formatGlassStrength,
    isInert: (glass: TRenderGlassSettings) => glass.mode === ERenderGlassMode.BLENDED,
    label: "Refraction",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.glass.refraction, 0.05),
  },
};
