import { formatDegrees, formatNumber, formatPercent } from "@xrf/format";
import { ERenderFoliageMode, RENDER_STRONGEST_WIND, RenderFoliageMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { DEFAULT_RENDER_GRASS_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import {
  TRenderFoliageSettings,
  TRenderGrassSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Game's grass density, `r__detail_density`: a spacing, so a smaller value plants more.
 */
const GAME_GRASS_DENSITY: number = DEFAULT_RENDER_GRASS_SETTINGS.density;

/**
 * Converts the engine's density, a spacing between tufts, to a multiple of the game's; higher is denser.
 */
export function toGrassDensityScale(density: number): number {
  return GAME_GRASS_DENSITY / density;
}

/**
 * Converts a multiple of the game's density to the engine's, a spacing between tufts.
 */
export function fromGrassDensityScale(scale: number): number {
  return GAME_GRASS_DENSITY / scale;
}

/**
 * Slider bounds of the grass density, as multiples of the game's.
 */
export const RENDER_GRASS_DENSITY_LIMITS: IRenderLimits = {
  max: toGrassDensityScale(RENDER_FEATURE_SCHEMA.grass.density.min),
  min: toGrassDensityScale(RENDER_FEATURE_SCHEMA.grass.density.max),
  step: 0.05,
};

/**
 * Formats a strength of the flow-field foliage motion.
 */
export function formatFoliageStrength(strength: number): string {
  return formatNumber(strength, 2);
}

/**
 * Formats a share of the strongest wind as a speed in m/s.
 */
export function formatWindShare(share: number): string {
  return `${formatNumber(share * RENDER_STRONGEST_WIND, 1)} m/s`;
}

/**
 * Formats the engine's density as a multiple of the game's.
 */
export function formatGrassDensity(density: number): string {
  return `${formatNumber(toGrassDensityScale(density), 2)}×`;
}

/**
 * Formats a grass radius in metres.
 */
export function formatGrassRadius(radius: number): string {
  return `${formatNumber(radius, 0)} m`;
}

/**
 * Formats how many of the sun's nearest cascades grass is drawn into; "none" leaves its shadows to the contact shadows.
 */
export function formatGrassShadowCascades(cascades: number): string {
  if (cascades <= 0) {
    return "none";
  }

  return cascades === 1 ? "1 cascade" : `${formatNumber(cascades, 0)} cascades`;
}

/**
 * Formats the share of light that the shadows of grass or leaves block.
 */
export function formatGrassShadowStrength(strength: number): string {
  return formatPercent(strength);
}

/**
 * Formats the slope past which no grass grows, in degrees.
 */
export function formatGrassSlopeLimit(slope: number): string {
  return formatDegrees(slope);
}

/**
 * Formats a grass height as a multiple of the game's.
 */
export function formatGrassHeight(height: number): string {
  return `${formatNumber(height, 1)}×`;
}

const RENDER_FOLIAGE_MODE_DESCRIPTIONS: Readonly<Record<RenderFoliageMode, string>> = {
  [ERenderFoliageMode.SWAY]:
    "Leans each tree by the weather's tree wind and waves each tuft on its own, as the game does.",
  [ERenderFoliageMode.FLOW_FIELD]:
    "Swings trunks downwind and moves branches and grass on a flow field drifting with the wind.",
};

/**
 * Describes a foliage motion mode.
 */
export function explainRenderFoliageMode(mode: RenderFoliageMode): string {
  return RENDER_FOLIAGE_MODE_DESCRIPTIONS[mode];
}

/**
 * Options of the foliage motion mode.
 */
export const RENDER_FOLIAGE_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderFoliageMode>> = [
  { label: "Sway", value: ERenderFoliageMode.SWAY },
  { label: "Flow field", value: ERenderFoliageMode.FLOW_FIELD },
];

/**
 * Returns whether grass casts no shadows, so its shadow values change nothing.
 */
function isUnshadowedGrass(grass: TRenderGrassSettings): boolean {
  return !grass.isShadowed;
}

/**
 * Control declarations of the grass settings.
 *
 * The density has a custom control, as a multiple of the game's within `RENDER_GRASS_DENSITY_LIMITS`.
 */
export const RENDER_GRASS_SETTINGS: TRenderSettings<TRenderGrassSettings> = {
  bending: { control: ERenderSettingControl.CUSTOM, label: "Bending" },
  density: {
    control: ERenderSettingControl.CUSTOM,
    description: "Multiplier over the game's density. Higher costs more to generate and draw.",
    label: "Density",
  },
  foliage: { control: ERenderSettingControl.CUSTOM, label: "Foliage" },
  height: {
    control: ERenderSettingControl.SLIDER,
    description: "Height multiplier.",
    format: formatGrassHeight,
    label: "Height",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.height, 0.1),
  },
  isAligned: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Stands each tuft along its ground's slope rather than straight up.",
    entryLabel: "Follow slope",
    label: "Aligned to the ground",
  },
  isEnabled: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Off, terrain is drawn bare.",
    label: "Grass",
  },
  isShadowed: {
    control: ERenderSettingControl.CHECKBOX,
    description:
      "Casts shadows from the grass: by the contact shadows, and as cards traced under ray reconstruction or in the " +
      "sun's nearest cascades.",
    label: "Shadows",
  },
  radius: {
    control: ERenderSettingControl.SLIDER,
    description: "Draw distance in metres, fading at the edge.",
    format: formatGrassRadius,
    label: "Radius",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.radius, 1),
  },
  shadowCascades: {
    control: ERenderSettingControl.SLIDER,
    description:
      "How many of the sun's nearest cascades draw the grass's own shadows, as far as the radius; the contact " +
      "shadows shade the rest.",
    entryLabel: "Cascades",
    format: formatGrassShadowCascades,
    isInert: isUnshadowedGrass,
    label: "Shadow cascades",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.shadowCascades, 1),
  },
  shadowRadius: {
    control: ERenderSettingControl.SLIDER,
    description: "How far from the camera the grass casts shadows, fading out over the last fifth.",
    entryLabel: "Radius",
    format: formatGrassRadius,
    isInert: isUnshadowedGrass,
    label: "Shadow radius",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.shadowRadius, 1),
  },
  shadowStrength: {
    control: ERenderSettingControl.SLIDER,
    description: "How dark the grass's shadows are: full blocks the light as a wall does, less lets some through.",
    entryLabel: "Strength",
    format: formatGrassShadowStrength,
    isInert: isUnshadowedGrass,
    label: "Shadow strength",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.shadowStrength, 0.05),
  },
  slopeLimit: {
    control: ERenderSettingControl.SLIDER,
    description: "Degrees of slope past which no grass grows, thinning out over the last fifth; 90 for none.",
    format: formatGrassSlopeLimit,
    label: "Slope limit",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.slopeLimit, 1),
  },
};

/**
 * Creates the slider of a flow-field foliage value, inert in the game's motion.
 */
function toFoliageSlider(
  label: string,
  limits: IRenderLimits,
  format: (value: number) => string = formatFoliageStrength
): IRenderSliderSetting<TRenderFoliageSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    format,
    isInert: (foliage: TRenderFoliageSettings) => foliage.mode !== ERenderFoliageMode.FLOW_FIELD,
    label,
    limits,
  };
}

/**
 * Control declarations of the foliage settings: its motion, and the light through its leaves.
 */
export const RENDER_FOLIAGE_SETTINGS: TRenderSettings<TRenderFoliageSettings> = {
  grassPush: toFoliageSlider("Grass push", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.grassPush, 0.05)),
  grassSpeed: toFoliageSlider("Grass speed", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.grassSpeed, 0.1)),
  grassTurbulence: toFoliageSlider(
    "Grass turbulence",
    toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.grassTurbulence, 0.05)
  ),
  grassWave: toFoliageSlider("Grass wave", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.grassWave, 0.05)),
  gusts: {
    ...toFoliageSlider("Gusts", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.gusts, 0.05)),
    description: "Gusts travelling with the wind over trees and grass; none at 0.",
  },
  gustSpacing: {
    ...toFoliageSlider(
      "Gust spacing",
      toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.gustSpacing, 1),
      formatGrassRadius
    ),
    isInert: (foliage: TRenderFoliageSettings) => foliage.mode !== ERenderFoliageMode.FLOW_FIELD || foliage.gusts <= 0,
  },
  minSpeed: toFoliageSlider(
    "Least wind",
    toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.minSpeed, 0.01),
    formatWindShare
  ),
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderFoliageMode,
    isEntryDescribed: true,
    label: "Mode",
    options: RENDER_FOLIAGE_MODE_OPTIONS,
  },
  // The Grass popover heads it "Leaves' shadows".
  shadowStrength: {
    control: ERenderSettingControl.SLIDER,
    description:
      "How dark the sun's shadows of trees' leaves are: full blocks the sun as a trunk does, less lets some through.",
    entryLabel: "Strength",
    format: formatGrassShadowStrength,
    label: "Leaves' shadow strength",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.shadowStrength, 0.05),
  },
  // The Grass popover heads these two "Light through leaves".
  sssColor: {
    ...toFoliageSlider("Sun colour through leaves", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.sssColor, 0.05)),
    entryLabel: "Sun colour",
  },
  sssIntensity: {
    ...toFoliageSlider("Light through leaves", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.sssIntensity, 0.05)),
    entryLabel: "Strength",
  },
  treesBend: toFoliageSlider("Trunk bend", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.treesBend, 0.05)),
  treesSpeed: toFoliageSlider("Branches speed", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.treesSpeed, 0.1)),
  treesTrunk: toFoliageSlider("Trunk speed", toRenderLimits(RENDER_FEATURE_SCHEMA.grass.foliage.treesTrunk, 0.01)),
};
