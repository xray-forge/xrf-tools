import {
  RENDER_DEFAULT_OBJECT_LOOK,
  RENDER_OBJECT_LOOK_SCHEMA,
  RenderObjectLight,
  RenderObjectLook,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { INVENTORY_ICON_GRID_SQUARE_BASE } from "@xrf/ipc/types/xrf-sprite";
import { clamp } from "@xrf/math";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import { listRenderNumberFieldPaths, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import { IRenderNumberField } from "@/core/render/lib/settings/schema/render-setting-field";
import { TRenderSettingSchema } from "@/core/render/lib/settings/schema/render-setting-schema";
import { parseRenderSettings, resolveRenderSettings } from "@/core/render/lib/settings/schema/render-setting-values";
import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/** A light standing about the icon's picture rather than its model, so turning the model keeps the light in place. */
export type TVisualIconLight = TSettled<RenderObjectLight>;

/** How an icon is lit and developed. */
export type TVisualIconLook = TSettled<RenderObjectLook>;

/** A light's colour, each channel zero to one. */
export type TVisualIconColor = TVisualIconLight["color"];

/** The lights of a look, by what each is for. */
export type TVisualIconLightRole = "fill" | "key" | "rim";

/** Everything that decides a model's icon beside the model itself and how it stands. */
export interface IVisualIconSettings {
  /** Inventory cells the item takes. */
  columns: number;
  rows: number;
  /** Pixels a cell is drawn with on each side. */
  density: number;
  /** Degrees. */
  yaw: number;
  pitch: number;
  roll: number;
  /** Degrees of the lens, zero for parallel rays. */
  fieldOfView: number;
  /** The share of the picture kept empty along each edge. */
  margin: number;
  look: TVisualIconLook;
}

/** A look to start from, for one kind of item. */
export interface IVisualIconPreset {
  id: string;
  label: string;
  look: TVisualIconLook;
}

/** Pixels a cell is offered to be drawn with: what the engine's sheets hold, and multiples of it. */
export const VISUAL_ICON_DENSITIES: ReadonlyArray<number> = [1, 2, 4].map(
  (scale: number) => scale * INVENTORY_ICON_GRID_SQUARE_BASE
);

/** A number of the icon's own, before its bounds. */
const NUMBER = {
  isInteger: false,
  isTuning: false,
  kind: "number",
  none: null,
  recommended: null,
  wastedAbove: null,
} as const;

/** What the icon's settings take: the look as the renderer's contract describes it and holds it, the rest the page's. */
const SCHEMA: TRenderSettingSchema<IVisualIconSettings> = {
  columns: { ...NUMBER, isInteger: true, max: 10, min: 1 },
  density: {
    ...NUMBER,
    isInteger: true,
    max: Math.max(...VISUAL_ICON_DENSITIES),
    min: INVENTORY_ICON_GRID_SQUARE_BASE,
  },
  fieldOfView: { ...NUMBER, max: 60, min: 0 },
  look: RENDER_OBJECT_LOOK_SCHEMA as unknown as TRenderSettingSchema<TVisualIconLook>,
  margin: { ...NUMBER, max: 0.25, min: 0 },
  pitch: { ...NUMBER, max: 90, min: -90 },
  roll: { ...NUMBER, max: 180, min: -180 },
  rows: { ...NUMBER, isInteger: true, max: 6, min: 1 },
  yaw: { ...NUMBER, max: 180, min: -180 },
};

/** Every number by its place among the settings, which its slider finds its default by. */
const PATHS: ReadonlyMap<IRenderNumberField, TRenderFeaturePath> = listRenderNumberFieldPaths(SCHEMA);

function toLightLimits({
  angle,
  elevation,
  intensity,
}: TRenderSettingSchema<TVisualIconLight>): Record<"angle" | "elevation" | "intensity", IRenderLimits> {
  return {
    angle: toRenderLimits(angle, 1, PATHS),
    elevation: toRenderLimits(elevation, 1, PATHS),
    intensity: toRenderLimits(intensity, 0.1, PATHS),
  };
}

/** The bounds each value is offered between, and the step it moves by. */
export const VISUAL_ICON_LIMITS = {
  columns: toRenderLimits(SCHEMA.columns, 1, PATHS),
  fieldOfView: toRenderLimits(SCHEMA.fieldOfView, 1, PATHS),
  look: {
    ambientIntensity: toRenderLimits(SCHEMA.look.ambientIntensity, 0.05, PATHS),
    bounce: toRenderLimits(SCHEMA.look.bounce, 0.05, PATHS),
    contrast: toRenderLimits(SCHEMA.look.contrast, 0.05, PATHS),
    fill: toLightLimits(SCHEMA.look.fill),
    key: toLightLimits(SCHEMA.look.key),
    occlusionRadius: toRenderLimits(SCHEMA.look.occlusionRadius, 0.01, PATHS),
    occlusionStrength: toRenderLimits(SCHEMA.look.occlusionStrength, 0.05, PATHS),
    reflections: toRenderLimits(SCHEMA.look.reflections, 0.05, PATHS),
    rim: toLightLimits(SCHEMA.look.rim),
    saturation: toRenderLimits(SCHEMA.look.saturation, 0.05, PATHS),
    sharpness: toRenderLimits(SCHEMA.look.sharpness, 0.05, PATHS),
  },
  margin: toRenderLimits(SCHEMA.margin, 0.01, PATHS),
  pitch: toRenderLimits(SCHEMA.pitch, 1, PATHS),
  roll: toRenderLimits(SCHEMA.roll, 1, PATHS),
  rows: toRenderLimits(SCHEMA.rows, 1, PATHS),
  yaw: toRenderLimits(SCHEMA.yaw, 1, PATHS),
} as const;

/**
 * @param color - A colour as typed, a channel of which may be past the brightest.
 * @returns It within the bounds the renderer holds it to, so what is shown is what is drawn.
 */
export function toVisualIconColor(color: ReadonlyArray<number>): TVisualIconColor {
  const { max, min } = SCHEMA.look.ambientColor;
  const [red, green, blue] = color;

  return [clamp(red, min, max), clamp(green, min, max), clamp(blue, min, max)];
}

/**
 * @param settings - How an icon is turned, lit and sized.
 * @returns The same without the effects finishing it, to judge them against.
 */
export function toUnfinishedVisualIcon(settings: IVisualIconSettings): IVisualIconSettings {
  return { ...settings, look: { ...settings.look, reflections: 0, sharpness: 0 } };
}

/** The renderer's own default: white light, under which a texture keeps its own colours. */
const NEUTRAL_LOOK: TVisualIconLook = RENDER_DEFAULT_OBJECT_LOOK as TVisualIconLook;

/** An orange edge and richer colours, which set grey metal off and redden skin or cloth. */
const WARM_LOOK: TVisualIconLook = {
  ...NEUTRAL_LOOK,
  rim: { ...NEUTRAL_LOOK.rim, color: [1, 0.7, 0.4], intensity: 2.4 },
  saturation: 1.35,
};

/** Blackened metal and dark wood: the warm look under harder light, with a brighter edge, which would bleach anything pale. */
const DARK_METAL_LOOK: TVisualIconLook = {
  ...WARM_LOOK,
  ambientIntensity: 1,
  contrast: 1.1,
  key: { ...WARM_LOOK.key, intensity: 2.4 },
  rim: { ...WARM_LOOK.rim, intensity: 3.6 },
  saturation: 1.25,
};

/** The looks offered to start from. */
export const VISUAL_ICON_PRESETS: ReadonlyArray<IVisualIconPreset> = [
  { id: "neutral", label: "Neutral", look: NEUTRAL_LOOK },
  { id: "warm", label: "Warm", look: WARM_LOOK },
  { id: "dark-metal", label: "Dark metal", look: DARK_METAL_LOOK },
];

/** A rifle from a front quarter, the widest of the original icons. */
export const DEFAULT_VISUAL_ICON_SETTINGS: IVisualIconSettings = {
  columns: 5,
  density: 2 * INVENTORY_ICON_GRID_SQUARE_BASE,
  fieldOfView: 24,
  look: NEUTRAL_LOOK,
  margin: 0.04,
  pitch: 14,
  roll: 0,
  rows: 2,
  yaw: 112,
};

/**
 * @param stored - What was stored for the icon, parsed from wherever it is kept.
 * @returns The settings, each number held to its bounds, the default for any value missing or of another type.
 */
export function toVisualIconSettings(stored: unknown): IVisualIconSettings {
  return resolveRenderSettings(
    SCHEMA,
    DEFAULT_VISUAL_ICON_SETTINGS,
    parseRenderSettings(SCHEMA, stored)
  ) as IVisualIconSettings;
}
