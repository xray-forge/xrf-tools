import {
  DEFAULT_ICON_DENSITY,
  DEFAULT_ICON_VIEW,
  ICON_DENSITIES,
  ICON_VIEW_SCHEMA,
  ICON_VIEWS,
  IconRenderConfig,
  IconView,
  IconViewEntry,
} from "@xrf/ipc/types/xrf-icon-renderer";
import { Item } from "@xrf/ipc/types/xrf-item";
import {
  RENDER_DEFAULT_OBJECT_LOOK,
  RENDER_OBJECT_LOOK_SCHEMA,
  RenderObjectLight,
  RenderObjectLook,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { clamp } from "@xrf/math";
import { Maybe, Nullable } from "@xrf/types";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import { listRenderNumberFieldPaths, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import { IRenderNumberField } from "@/core/render/lib/settings/schema/render-setting-field";
import { TRenderSettingSchema } from "@/core/render/lib/settings/schema/render-setting-schema";
import { parseRenderSettings, resolveRenderSettings } from "@/core/render/lib/settings/schema/render-setting-values";
import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/** A light standing about the icon's picture rather than its model, so turning the model keeps the light in place. */
export type TVisualIconLight = TSettled<RenderObjectLight>;

/** How a model is turned towards its icon's viewer, and how it fills the picture. */
export type TVisualIconView = TSettled<IconView>;

/** How an icon is lit and developed. */
export type TVisualIconLook = TSettled<RenderObjectLook>;

/** A light's colour, each channel zero to one. */
export type TVisualIconColor = TVisualIconLight["color"];

/** The lights of a look, by what each is for. */
export type TVisualIconLightRole = "fill" | "key" | "rim";

/** Everything that decides a model's icon beside the model itself and how it stands. */
export interface IVisualIconSettings extends TVisualIconView {
  /** Inventory cells the item takes. */
  columns: number;
  rows: number;
  /** Pixels a cell is drawn with on each side. */
  density: number;
  look: TVisualIconLook;
}

/** A number of the icon's size, before its bounds. */
const NUMBER = {
  isInteger: false,
  isTuning: false,
  kind: "number",
  none: null,
  recommended: null,
  wastedAbove: null,
} as const;

/** What the icon's settings take: its view and look as the renderers describe and hold them, its size the page's. */
const SCHEMA: TRenderSettingSchema<IVisualIconSettings> = {
  ...(ICON_VIEW_SCHEMA as unknown as TRenderSettingSchema<TVisualIconView>),
  columns: { ...NUMBER, isInteger: true, max: 10, min: 1 },
  density: { ...NUMBER, isInteger: true, max: Math.max(...ICON_DENSITIES), min: Math.min(...ICON_DENSITIES) },
  look: RENDER_OBJECT_LOOK_SCHEMA as unknown as TRenderSettingSchema<TVisualIconLook>,
  rows: { ...NUMBER, isInteger: true, max: 6, min: 1 },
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

/** A rifle's, for a model opened as no item. */
export const DEFAULT_VISUAL_ICON_SETTINGS: IVisualIconSettings = {
  ...(DEFAULT_ICON_VIEW as TVisualIconView),
  columns: 5,
  density: DEFAULT_ICON_DENSITY,
  look: RENDER_DEFAULT_OBJECT_LOOK as TVisualIconLook,
  rows: 2,
};

/**
 * @param item - Item an icon is of, or none for a model opened as no item.
 * @param render - How its configs draw it, or none where they do not say.
 * @returns What its icon starts from: the cells its configs give it, drawn as they say or else seen as its kind is.
 */
export function getDefaultVisualIconSettings(
  item: Nullable<Item>,
  render: Nullable<IconRenderConfig>
): IVisualIconSettings {
  if (!item) {
    return DEFAULT_VISUAL_ICON_SETTINGS;
  }

  const view: Maybe<IconView> =
    render?.view ?? ICON_VIEWS.find((it: IconViewEntry) => it.category === item.category)?.view;

  return {
    ...DEFAULT_VISUAL_ICON_SETTINGS,
    ...(view as Maybe<TVisualIconView>),
    columns: item.icon.cells.columns,
    look: (render?.look as Maybe<TVisualIconLook>) ?? DEFAULT_VISUAL_ICON_SETTINGS.look,
    rows: item.icon.cells.rows,
  };
}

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
