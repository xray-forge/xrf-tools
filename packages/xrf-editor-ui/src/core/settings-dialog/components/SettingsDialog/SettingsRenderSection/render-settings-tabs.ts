import { ComponentType } from "react";

import { isRenderFeatureCustom } from "@/core/render/lib/settings/choice/render-feature-choice";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset } from "@/core/render/lib/settings/choice/render-preset";

import { SettingsRendererAmbientOcclusion } from "./SettingsRendererAmbientOcclusion";
import { SettingsRendererAntialiasing } from "./SettingsRendererAntialiasing";
import { SettingsRendererBloom } from "./SettingsRendererBloom";
import { SettingsRendererCamera } from "./SettingsRendererCamera";
import { SettingsRendererContactShadows } from "./SettingsRendererContactShadows";
import { SettingsRendererCulling } from "./SettingsRendererCulling";
import { SettingsRendererDebanding } from "./SettingsRendererDebanding";
import { SettingsRendererDisplay } from "./SettingsRendererDisplay";
import { SettingsRendererExposure } from "./SettingsRendererExposure";
import { SettingsRendererFog } from "./SettingsRendererFog";
import { SettingsRendererGlass } from "./SettingsRendererGlass";
import { SettingsRendererGrass } from "./SettingsRendererGrass";
import { SettingsRendererIndirectLight } from "./SettingsRendererIndirectLight";
import { SettingsRendererLights } from "./SettingsRendererLights";
import { SettingsRendererLod } from "./SettingsRendererLod";
import { SettingsRendererParallax } from "./SettingsRendererParallax";
import { SettingsRendererPuddles } from "./SettingsRendererPuddles";
import { SettingsRendererRainDrops } from "./SettingsRendererRainDrops";
import { SettingsRendererRayTracedReflections } from "./SettingsRendererRayTracedReflections";
import { SettingsRendererReflections } from "./SettingsRendererReflections";
import { SettingsRendererShadows } from "./SettingsRendererShadows";
import { SettingsRendererTerrain } from "./SettingsRendererTerrain";
import { SettingsRendererVolumetric } from "./SettingsRendererVolumetric";
import { SettingsRendererWater } from "./SettingsRendererWater";
import { SettingsRendererWaterReflection } from "./SettingsRendererWaterReflection";

/**
 * Tabs of the render settings.
 */
export enum ERenderSettingsTab {
  DISPLAY = "display",
  IMAGE = "image",
  LIGHTING = "lighting",
  SHADOWS = "shadows",
  WORLD = "world",
  ADVANCED = "advanced",
}

/**
 * Tab with the feature groups it sets and the sections it shows.
 */
export interface IRenderSettingsTab {
  id: ERenderSettingsTab;
  label: string;
  /** Feature groups the tab sets, each in one tab only; empty when no preset affects the tab. */
  features: ReadonlyArray<keyof IRenderFeatureSettings>;
  /** Sections from top to bottom. */
  sections: ReadonlyArray<ComponentType>;
}

/**
 * Tabs in display order.
 */
export const RENDER_SETTINGS_TABS: ReadonlyArray<IRenderSettingsTab> = [
  {
    features: [],
    id: ERenderSettingsTab.DISPLAY,
    label: "Display",
    sections: [SettingsRendererDisplay],
  },
  {
    features: [
      "antialiasing",
      "textureFiltering",
      "textureQuality",
      "upscaling",
      "exposure",
      "colorSpace",
      "lightLevel",
      "sunTint",
      "displayTransform",
      "grading",
      "tonemap",
      "mipChainBloom",
      "debanding",
      "camera",
    ],
    id: ERenderSettingsTab.IMAGE,
    label: "Image",
    sections: [
      SettingsRendererAntialiasing,
      SettingsRendererExposure,
      SettingsRendererBloom,
      SettingsRendererDebanding,
      SettingsRendererCamera,
    ],
  },
  {
    features: ["lights", "volumetric", "ambientOcclusion", "indirectLight", "reflections", "rain"],
    id: ERenderSettingsTab.LIGHTING,
    label: "Lighting",
    sections: [
      SettingsRendererLights,
      SettingsRendererVolumetric,
      SettingsRendererAmbientOcclusion,
      SettingsRendererIndirectLight,
      SettingsRendererReflections,
      SettingsRendererWaterReflection,
      SettingsRendererRayTracedReflections,
      SettingsRendererRainDrops,
      SettingsRendererPuddles,
    ],
  },
  {
    features: ["shadows"],
    id: ERenderSettingsTab.SHADOWS,
    label: "Shadows",
    sections: [SettingsRendererShadows, SettingsRendererContactShadows],
  },
  {
    features: ["water", "glass", "grass", "fog", "parallax", "terrain"],
    id: ERenderSettingsTab.WORLD,
    label: "World",
    sections: [
      SettingsRendererWater,
      SettingsRendererGlass,
      SettingsRendererGrass,
      SettingsRendererFog,
      SettingsRendererParallax,
      SettingsRendererTerrain,
    ],
  },
  {
    features: ["lod", "isOcclusionCulled", "isDepthPrepassed"],
    id: ERenderSettingsTab.ADVANCED,
    label: "Advanced",
    sections: [SettingsRendererLod, SettingsRendererCulling],
  },
];

/**
 * Returns whether a preset affects a tab, so the preset is shown above its sections.
 *
 * @param tab - Tab to check.
 */
export function isPresetRenderSettingsTab(tab: IRenderSettingsTab): boolean {
  return tab.features.length > 0;
}

/**
 * Returns whether any feature of a tab differs from the preset.
 *
 * @param tab - Tab to check.
 * @param features - Every renderer feature, resolved from the settings.
 * @param preset - Preset to compare with.
 */
export function isCustomRenderSettingsTab(
  tab: IRenderSettingsTab,
  features: IRenderFeatureSettings,
  preset: ERenderPreset
): boolean {
  return tab.features.some((group: keyof IRenderFeatureSettings) => isRenderFeatureCustom(features, preset, group));
}
