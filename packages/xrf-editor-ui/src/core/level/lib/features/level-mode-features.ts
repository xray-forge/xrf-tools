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

/** The view overrides a popover offers as a toggle between two modes, the second tuned by every value listed. */
export type TLevelModeFeatureKey = "debanding" | "glass" | "indirectLight" | "volumetric";

/** How one of them is drawn. */
export type TLevelModeFeatureMode<K extends TLevelModeFeatureKey> = IRenderFeatureSettings[K]["mode"];

/** How a popover offers one of them: a toggle for the mode its values tune, over those values. */
export interface ILevelModeFeature<K extends TLevelModeFeatureKey> {
  /** Names the toggle that draws the tuned mode. */
  label: string;
  /** What a mode draws, said under the toggle. */
  explain: (mode: TLevelModeFeatureMode<K>) => string;
  /** The mode drawn with the toggle off. */
  off: TLevelModeFeatureMode<K>;
  /** The mode drawn with the toggle on, which the values tune. */
  on: TLevelModeFeatureMode<K>;
  /** How each of its settings is set. */
  settings: TRenderSettings<IRenderFeatureSettings[K]>;
  /** The values tuning the mode drawn with the toggle on, as the popover lists them. */
  names: ReadonlyArray<Exclude<keyof IRenderFeatureSettings[K], "mode">>;
}

/** Each feature offered as a toggle between two modes, as its popover offers it. */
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
