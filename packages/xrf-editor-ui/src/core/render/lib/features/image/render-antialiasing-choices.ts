import {
  ERenderAntialiasing,
  ERenderDlssAvailability,
  ERenderTextureFiltering,
  ERenderTextureQuality,
  RenderAntialiasing,
  RenderDlssAvailability,
  RenderTextureFiltering,
  RenderTextureQuality,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderAntialiasingSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_ANTIALIASING_NAMES: Readonly<Record<RenderAntialiasing, string>> = {
  [ERenderAntialiasing.NONE]: "None",
  [ERenderAntialiasing.FXAA]: "FXAA",
  [ERenderAntialiasing.SMAA]: "SMAA",
  [ERenderAntialiasing.TAA]: "TAA",
  [ERenderAntialiasing.FSR]: "FSR 3.1",
  [ERenderAntialiasing.DLSS]: "DLSS",
};

/**
 * Returns the label of an antialiasing mode.
 */
export function describeRenderAntialiasing(mode: RenderAntialiasing): string {
  return RENDER_ANTIALIASING_NAMES[mode];
}

/**
 * Returns the mode the renderer draws with: FSR replaces DLSS on a GPU without it.
 *
 * @param mode - Mode chosen in the settings.
 * @param dlss - Availability of DLSS on the GPU.
 */
export function toDrawnAntialiasing(mode: RenderAntialiasing, dlss: RenderDlssAvailability): RenderAntialiasing {
  return mode === ERenderAntialiasing.DLSS && dlss !== ERenderDlssAvailability.AVAILABLE
    ? ERenderAntialiasing.FSR
    : mode;
}

/**
 * Returns whether a mode resolves frames temporally: TAA, FSR or DLSS.
 *
 * RCAS sharpens such a frame at any size.
 */
export function isTemporalAntialiasing(mode: RenderAntialiasing): boolean {
  return mode === ERenderAntialiasing.TAA || mode === ERenderAntialiasing.FSR || mode === ERenderAntialiasing.DLSS;
}

/**
 * Options of the antialiasing mode.
 */
const RENDER_ANTIALIASING_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderAntialiasing>> = Object.values(
  ERenderAntialiasing
).map((value: RenderAntialiasing) => ({ label: describeRenderAntialiasing(value), value }));

const RENDER_TEXTURE_FILTERING_NAMES: Readonly<Record<RenderTextureFiltering, string>> = {
  [ERenderTextureFiltering.TRILINEAR]: "Trilinear",
  [ERenderTextureFiltering.ANISOTROPIC2]: "Anisotropic 2×",
  [ERenderTextureFiltering.ANISOTROPIC4]: "Anisotropic 4×",
  [ERenderTextureFiltering.ANISOTROPIC8]: "Anisotropic 8×",
  [ERenderTextureFiltering.ANISOTROPIC16]: "Anisotropic 16×",
};

/**
 * Options of the texture filtering.
 */
const RENDER_TEXTURE_FILTERING_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderTextureFiltering>> = Object.values(
  ERenderTextureFiltering
).map((value: RenderTextureFiltering) => ({
  label: RENDER_TEXTURE_FILTERING_NAMES[value],
  value,
}));

/**
 * Control declarations of the antialiasing and texture filtering settings.
 */
export const RENDER_ANTIALIASING_SETTINGS: TRenderSettings<TRenderAntialiasingSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA,
  {
    antialiasing: {
      control: ERenderSettingControl.CHOICE,
      label: "Antialiasing",
      options: RENDER_ANTIALIASING_OPTIONS,
    },
    textureFiltering: {
      control: ERenderSettingControl.CHOICE,
      label: "Texture filtering",
      options: RENDER_TEXTURE_FILTERING_OPTIONS,
    },
  }
);

/**
 * Options of the texture quality, lowest first; every preset sets Full.
 */
export const RENDER_TEXTURE_QUALITY_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderTextureQuality>> = [
  { label: "Low (512)", value: ERenderTextureQuality.LOW },
  { label: "Medium (1024)", value: ERenderTextureQuality.MEDIUM },
  { label: "High (2048)", value: ERenderTextureQuality.HIGH },
  { label: "Full", value: ERenderTextureQuality.FULL },
];
