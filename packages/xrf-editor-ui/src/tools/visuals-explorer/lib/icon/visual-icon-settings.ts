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

/** How a model's icon is drawn, and the size of its picture. */
export interface IVisualIconSettings extends IIconSettings {
  /** Inventory cells the item takes. */
  columns: number;
  rows: number;
  /** Pixels a cell is drawn with on each side. */
  density: number;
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

/** What the settings take: the icon's as any, its size the page's. */
const SCHEMA: TRenderSettingSchema<IVisualIconSettings> = {
  ...ICON_SETTINGS_SCHEMA,
  columns: { ...NUMBER, isInteger: true, max: 10, min: 1 },
  density: { ...NUMBER, isInteger: true, max: Math.max(...ICON_DENSITIES), min: Math.min(...ICON_DENSITIES) },
  rows: { ...NUMBER, isInteger: true, max: 6, min: 1 },
};

/** Every number by its place among the settings, which its slider finds its default by. */
const PATHS: ReadonlyMap<IRenderNumberField, TRenderFeaturePath> = listRenderNumberFieldPaths(SCHEMA);

/** The bounds its size is offered between, and the step each moves by. */
export const VISUAL_ICON_SIZE_LIMITS = {
  columns: toRenderLimits(SCHEMA.columns, 1, PATHS),
  rows: toRenderLimits(SCHEMA.rows, 1, PATHS),
} as const;

/** A rifle's, for a model opened as no item. */
export const DEFAULT_VISUAL_ICON_SETTINGS: IVisualIconSettings = {
  ...DEFAULT_ICON_SETTINGS,
  columns: 5,
  density: DEFAULT_ICON_DENSITY,
  rows: 2,
};

/**
 * @param item - Item an icon is of, or none for a model opened as no item.
 * @param render - How it is drawn, or none where that did not read.
 * @returns What its icon starts from: the cells its configs give it, drawn so or else as a model of no item is.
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
