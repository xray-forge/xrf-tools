import { formatNumber, formatPercent } from "@xrf/format";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { RENDER_SHADOW_CASCADE_WIDTHS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { TRenderShadowSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Options of the cascade count.
 */
export const RENDER_SHADOW_CASCADE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<string>> =
  RENDER_SHADOW_CASCADE_WIDTHS.map((_, index: number) => ({ label: String(index + 1), value: String(index + 1) }));

/**
 * Formats cascade widths in metres as a list, the last joined by "and".
 */
export function formatCascadeWidths(widths: ReadonlyArray<number>): string {
  return `${widths.slice(0, -1).join(", ")} and ${widths.at(-1)} m`;
}

/**
 * Shadow map resolutions offered, in texels across.
 */
const RENDER_SHADOW_RESOLUTIONS: ReadonlyArray<number> = [1024, 1536, 2048, 4096];

export const RENDER_SHADOW_RESOLUTION_OPTIONS: ReadonlyArray<IChoiceFormRowOption<string>> =
  RENDER_SHADOW_RESOLUTIONS.map((value: number) => ({ label: String(value), value: String(value) }));

/**
 * Formats the width of a shadow's filter in texels, or "Hard" for none.
 */
export function formatShadowFilter(texels: number): string {
  return texels ? formatNumber(texels, 0) : "Hard";
}

/**
 * Formats the share of a cascade's width blended into the next, or "Hard" for none.
 */
export function formatCascadeBlend(blend: number): string {
  return blend > 0 ? formatPercent(blend) : "Hard";
}

/**
 * Formats a shadow's normal offset in texels; the label names the unit.
 */
export function formatShadowBias(bias: number): string {
  return formatNumber(bias, 2);
}

/**
 * Formats how many of the nearest cascades redraw their swaying trees.
 */
export function formatShadowSwayCascades(count: number): string {
  return count === 0 ? "None" : formatNumber(count, 0);
}

/**
 * Sway rates offered for the near cascades, in redraws a second; the far two redraw at half the rate.
 */
const RENDER_SHADOW_SWAY_RATES: ReadonlyArray<number> = [30, 60];

export const RENDER_SHADOW_SWAY_RATE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<string>> =
  RENDER_SHADOW_SWAY_RATES.map((rate: number) => ({ label: `${rate} Hz near, ${rate / 2} far`, value: String(rate) }));

/**
 * Returns the sway rate of each cascade, nearest first: `near` for the nearest two, half of it for the far two.
 *
 * @param near - Most redraws a second of the swaying trees in the nearest two cascades.
 */
export function toShadowSwayRates(near: number): Array<number> {
  return [near, near, near / 2, near / 2];
}

/**
 * Control declarations of the sun shadow settings.
 *
 * The cascades, the resolution and the sway rates have custom controls: a count, a few sizes and the near cascades'
 * rate.
 */
export const RENDER_SHADOW_SETTINGS: TRenderSettings<TRenderShadowSettings> = {
  bias: {
    control: ERenderSettingControl.SLIDER,
    description: "Offset along the surface normal, in texels. Prevents self-shadowing.",
    entryLabel: "Bias (texels)",
    format: formatShadowBias,
    label: "Normal offset (texels)",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.bias, 0.25),
  },
  blend: {
    control: ERenderSettingControl.SLIDER,
    description:
      "Transition band between cascades, as a share of cascade width. 0 switches abruptly, as the game does.",
    format: formatCascadeBlend,
    label: "Cascade blend",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.blend, 0.01),
  },
  cascades: {
    control: ERenderSettingControl.CUSTOM,
    description: `Cascade count. Widths: ${formatCascadeWidths(RENDER_SHADOW_CASCADE_WIDTHS)}.`,
    label: "Cascades",
  },
  contact: { control: ERenderSettingControl.CUSTOM, label: "Contact shadows" },
  filter: {
    control: ERenderSettingControl.SLIDER,
    description: "PCF kernel radius in texels. 0 gives hard edges.",
    format: formatShadowFilter,
    label: "Filter (texels)",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.filter, 1),
  },
  isEnabled: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Off, surfaces facing the sun are shaded by baked lighting alone.",
    label: "Sun shadows",
  },
  isStaggered: {
    control: ERenderSettingControl.CHECKBOX,
    description:
      "Updates far cascades every second and fourth frame. Exact for static scenes; keeps camera motion smooth.",
    label: "Staggered updates",
  },
  resolution: {
    control: ERenderSettingControl.CUSTOM,
    description: "Texels per cascade map. Higher is sharper and uses more memory.",
    entryLabel: "Resolution",
    label: "Map resolution (texels)",
  },
  swayCascades: {
    control: ERenderSettingControl.SLIDER,
    description: "How many of the nearest cascades show trees swaying. Fewer is cheaper; far shadows hold still.",
    format: formatShadowSwayCascades,
    label: "Swaying cascades",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.swayCascades, 1),
  },
  swayRates: {
    control: ERenderSettingControl.CUSTOM,
    description: "How often a second the cascades redraw swaying trees. Fewer is cheaper; their shadows step.",
    label: "Sway updates",
  },
};
