import {
  ERenderAntialiasing,
  ERenderDlssAvailability,
  ERenderTextureFiltering,
  RenderAntialiasing,
  RenderDlssAvailability,
  RenderTextureFiltering,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

const RENDER_ANTIALIASING_NAMES: Readonly<Record<RenderAntialiasing, string>> = {
  [ERenderAntialiasing.NONE]: "None",
  [ERenderAntialiasing.FXAA]: "FXAA",
  [ERenderAntialiasing.SMAA]: "SMAA",
  [ERenderAntialiasing.TAA]: "TAA",
  [ERenderAntialiasing.FSR]: "FSR 3.1",
  [ERenderAntialiasing.DLSS]: "DLSS",
};

const RENDER_ANTIALIASING_DESCRIPTIONS: Readonly<Record<RenderAntialiasing, string>> = {
  [ERenderAntialiasing.NONE]: "Draws every edge as it falls, unsmoothed.",
  [ERenderAntialiasing.FXAA]: "Smooths edges in one cheap pass, softening the image a little.",
  [ERenderAntialiasing.SMAA]: "Smooths edges by their shapes, sharp and stable.",
  [ERenderAntialiasing.TAA]: "Smooths edges over frames, foliage and thin geometry too.",
  [ERenderAntialiasing.FSR]: "Smooths and upscales over frames with AMD's FSR 3.1, steadiest on fine detail.",
  [ERenderAntialiasing.DLSS]:
    "Smooths and upscales with NVIDIA's learned model on an RTX GPU; FSR stands in elsewhere.",
};

/**
 * Describes an antialiasing mode.
 */
export function explainRenderAntialiasing(mode: RenderAntialiasing): string {
  return RENDER_ANTIALIASING_DESCRIPTIONS[mode];
}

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
export const RENDER_ANTIALIASING_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderAntialiasing>> = Object.values(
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
export const RENDER_TEXTURE_FILTERING_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderTextureFiltering>> =
  Object.values(ERenderTextureFiltering).map((value: RenderTextureFiltering) => ({
    label: RENDER_TEXTURE_FILTERING_NAMES[value],
    value,
  }));

/**
 * Options of the game's `texture_lod`, lowest quality first.
 *
 * Each is named after the extended engine's preset that sets it. The game's default is Medium; every preset here sets
 * Full.
 */
export const RENDER_TEXTURE_LOD_OPTIONS: ReadonlyArray<IChoiceFormRowOption<string>> = [
  { label: "Lowest", value: "4" },
  { label: "Low", value: "3" },
  { label: "Medium (game default)", value: "2" },
  { label: "High", value: "1" },
  { label: "Full (extreme)", value: "0" },
];
