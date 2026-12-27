import { formatCentimetres, formatNumber, formatPercent } from "@xrf/format";
import { ERenderContactShadowMode, RenderContactShadowMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderContactShadowSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats the length of a contact shadow's ray in metres.
 */
export function formatContactShadowLength(length: number): string {
  return `${formatNumber(length, 2)} m`;
}

/**
 * Formats the share of light a contact shadow removes.
 */
export function formatContactShadowIntensity(intensity: number): string {
  return formatPercent(intensity);
}

/**
 * Formats the assumed depth of an occluder in centimetres.
 */
export function formatContactShadowThickness(thickness: number): string {
  return formatCentimetres(thickness);
}

/**
 * Formats the number of depth reads along a contact shadow's ray.
 */
export function formatContactShadowSteps(steps: number): string {
  return formatNumber(steps, 0);
}

/**
 * Formats how many local lights cast contact shadows on a pixel at most, or "Sun only" for none.
 */
export function formatContactShadowLights(lights: number): string {
  return lights ? `${lights} light${lights > 1 ? "s" : ""}` : "Sun only";
}

/**
 * Options of the contact shadow mode.
 */
export const RENDER_CONTACT_SHADOW_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderContactShadowMode>> = [
  { label: "Cascades only", value: ERenderContactShadowMode.CASCADES_ONLY },
  { label: "Screen space", value: ERenderContactShadowMode.SCREEN_SPACE },
];

/**
 * Returns whether the maps alone shadow the sun, so the contact shadow values change nothing.
 */
function isEngineContactShadow(contact: TRenderContactShadowSettings): boolean {
  return contact.mode !== ERenderContactShadowMode.SCREEN_SPACE;
}

/**
 * Control declarations of the contact shadow settings.
 */
export const RENDER_CONTACT_SHADOW_SETTINGS: TRenderSettings<TRenderContactShadowSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.shadows.contact,
  {
    intensity: {
      control: ERenderSettingControl.SLIDER,
      format: formatContactShadowIntensity,
      isInert: isEngineContactShadow,
      label: "Intensity",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.contact.intensity, 0.05),
    },
    isFullResolution: {
      control: ERenderSettingControl.CHECKBOX,
      isEntryDescribed: true,
      isInert: isEngineContactShadow,
      label: "Full resolution",
    },
    length: {
      control: ERenderSettingControl.SLIDER,
      format: formatContactShadowLength,
      isInert: isEngineContactShadow,
      label: "Length",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.contact.length, 0.05),
    },
    lights: {
      control: ERenderSettingControl.SLIDER,
      format: formatContactShadowLights,
      isInert: isEngineContactShadow,
      label: "Lights",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.contact.lights, 1),
    },
    mode: {
      control: ERenderSettingControl.CHOICE,
      isEntryDescribed: true,
      label: "Mode",
      options: RENDER_CONTACT_SHADOW_MODE_OPTIONS,
    },
    steps: {
      control: ERenderSettingControl.SLIDER,
      format: formatContactShadowSteps,
      isInert: isEngineContactShadow,
      label: "Steps",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.contact.steps, 1),
    },
    thickness: {
      control: ERenderSettingControl.SLIDER,
      format: formatContactShadowThickness,
      isInert: isEngineContactShadow,
      label: "Thickness",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.shadows.contact.thickness, 0.01),
    },
  }
);
