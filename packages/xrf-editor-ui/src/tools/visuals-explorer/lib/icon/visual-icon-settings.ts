import { DEFAULT_ICON_DENSITY, ICON_DENSITIES, IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { Item } from "@xrf/ipc/types/xrf-item";
import { Nullable } from "@xrf/types";

import {
  DEFAULT_ICON_SETTINGS,
  ICON_SETTINGS_SCHEMA,
  IIconSettings,
  toIconSettings,
} from "@/core/icons/lib/icon-settings";
import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { listRenderNumberFieldPaths, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import { IRenderNumberField } from "@/core/render/lib/settings/schema/render-setting-field";
import { TRenderSettingSchema } from "@/core/render/lib/settings/schema/render-setting-schema";
import { parseRenderSettings, resolveRenderSettings } from "@/core/render/lib/settings/schema/render-setting-values";

/**
 * View and look of a model's icon, with the size of its picture.
 */
export interface IVisualIconSettings extends IIconSettings {
  /** Width of the icon in inventory cells. */
  columns: number;
  rows: number;
  /** Pixels per side of a cell. */
  density: number;
}

/**
 * Fields shared by the size settings, without their explanations and limits.
 */
const NUMBER = {
  isInteger: false,
  isTuning: false,
  kind: "number",
  none: null,
  recommended: null,
  wastedAbove: null,
} as const;

/**
 * Schema of the settings: the shared icon settings, then the size in cells and the density.
 */
const SCHEMA: TRenderSettingSchema<IVisualIconSettings> = {
  ...ICON_SETTINGS_SCHEMA,
  columns: { ...NUMBER, about: "Width of the icon, in inventory cells.", isInteger: true, max: 10, min: 1 },
  density: {
    ...NUMBER,
    about: "Pixels a side of a cell.",
    isInteger: true,
    max: Math.max(...ICON_DENSITIES),
    min: Math.min(...ICON_DENSITIES),
  },
  rows: { ...NUMBER, about: "Height of the icon, in inventory cells.", isInteger: true, max: 6, min: 1 },
};

/**
 * Path of every number field, by which a slider finds its default.
 */
const PATHS: ReadonlyMap<IRenderNumberField, TRenderFeaturePath> = listRenderNumberFieldPaths(SCHEMA);

/**
 * Slider limits of the icon's size, in cells.
 */
export const VISUAL_ICON_SIZE_LIMITS = {
  columns: toRenderLimits(SCHEMA.columns, 1, PATHS),
  rows: toRenderLimits(SCHEMA.rows, 1, PATHS),
} as const;

/**
 * Default settings, sized for a rifle, used for a model that was not opened from an item.
 */
export const DEFAULT_VISUAL_ICON_SETTINGS: IVisualIconSettings = {
  ...DEFAULT_ICON_SETTINGS,
  columns: 5,
  density: DEFAULT_ICON_DENSITY,
  rows: 2,
};

/**
 * Returns the default icon settings of an item: its size in cells and the way its configs draw it.
 *
 * @param item - Item the icon is for, or null for a model that was not opened from one.
 * @param render - Icon section of the configs, or null when there is none or it could not be read.
 * @returns The settings, with {@link DEFAULT_VISUAL_ICON_SETTINGS} for everything the configs do not give.
 */
export function getDefaultVisualIconSettings(
  item: Nullable<Item>,
  render: Nullable<IconRenderConfig>
): IVisualIconSettings {
  if (!item) {
    return DEFAULT_VISUAL_ICON_SETTINGS;
  }

  return {
    ...DEFAULT_VISUAL_ICON_SETTINGS,
    ...(render ? toIconSettings(render) : null),
    columns: item.icon.cells.columns,
    rows: item.icon.cells.rows,
  };
}

/**
 * Reads stored icon settings.
 *
 * @param stored - Parsed value from the storage.
 * @returns The settings, each number clamped to its limits, with the default for a missing or mistyped value.
 */
export function toVisualIconSettings(stored: unknown): IVisualIconSettings {
  return resolveRenderSettings(
    SCHEMA,
    DEFAULT_VISUAL_ICON_SETTINGS,
    parseRenderSettings(SCHEMA, stored)
  ) as IVisualIconSettings;
}
