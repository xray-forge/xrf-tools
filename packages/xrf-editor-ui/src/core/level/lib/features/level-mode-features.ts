import {
  ERenderDebandingMode,
  ERenderGlassMode,
  ERenderIndirectLightMode,
  ERenderVolumetricMode,
} from "@xrf/ipc/types/xrf-renderer-contract";

import {
  explainRenderDebandingMode,
  RENDER_DEBANDING_SETTINGS,
} from "@/core/render/lib/features/image/render-debanding-choices";
import {
  explainRenderVolumetricMode,
  RENDER_VOLUMETRIC_SETTINGS,
} from "@/core/render/lib/features/lighting/render-volumetric-choices";
import { TRenderSettings } from "@/core/render/lib/features/render-setting";
import {
  explainRenderIndirectLightMode,
  RENDER_INDIRECT_LIGHT_SETTINGS,
} from "@/core/render/lib/features/tracing/render-indirect-light-choices";
import { explainRenderGlassMode, RENDER_GLASS_SETTINGS } from "@/core/render/lib/features/world/render-glass-choices";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Features that a popover offers as a toggle between two modes.
 */
export type TLevelModeFeatureKey = "debanding" | "glass" | "indirectLight" | "volumetric";

/**
 * Mode of such a feature.
 */
export type TLevelModeFeatureMode<K extends TLevelModeFeatureKey> = IRenderFeatureSettings[K]["mode"];

/**
 * Popover description of a feature with two modes.
 */
export interface ILevelModeFeature<K extends TLevelModeFeatureKey> {
  /** Name of the toggle for the tuned mode. */
  label: string;
  /** Returns the note under the toggle that explains the current mode. */
  explain: (mode: TLevelModeFeatureMode<K>) => string;
  /** Mode with the toggle off. */
  off: TLevelModeFeatureMode<K>;
  /** Mode with the toggle on, which the values tune. */
  on: TLevelModeFeatureMode<K>;
  /** Declarations of the feature's settings. */
  settings: TRenderSettings<IRenderFeatureSettings[K]>;
  /** Settings of the tuned mode, in popover order. */
  names: ReadonlyArray<Exclude<keyof IRenderFeatureSettings[K], "mode">>;
}

/**
 * Popover description of each feature with two modes.
 */
export const LEVEL_MODE_FEATURES: { readonly [K in TLevelModeFeatureKey]: ILevelModeFeature<K> } = {
  debanding: {
    explain: explainRenderDebandingMode,
    label: "Debanding",
    names: [],
    off: ERenderDebandingMode.OFF,
    on: ERenderDebandingMode.SMOOTHED,
    settings: RENDER_DEBANDING_SETTINGS,
  },
  glass: {
    explain: explainRenderGlassMode,
    label: "Refractive glass",
    names: ["refraction"],
    off: ERenderGlassMode.BLENDED,
    on: ERenderGlassMode.REFRACTIVE,
    settings: RENDER_GLASS_SETTINGS,
  },
  indirectLight: {
    explain: explainRenderIndirectLightMode,
    label: "Indirect light",
    names: ["intensity", "radius", "steps"],
    off: ERenderIndirectLightMode.AMBIENT,
    on: ERenderIndirectLightMode.SCREEN_SPACE,
    settings: RENDER_INDIRECT_LIGHT_SETTINGS,
  },
  volumetric: {
    explain: explainRenderVolumetricMode,
    label: "Froxel volume",
    names: ["intensity", "anisotropy", "distance"],
    off: ERenderVolumetricMode.SHAFTS,
    on: ERenderVolumetricMode.FROXELS,
    settings: RENDER_VOLUMETRIC_SETTINGS,
  },
};
