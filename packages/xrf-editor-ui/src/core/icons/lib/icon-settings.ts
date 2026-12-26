import { comparer } from "@wirestate/mobx";
import { DEFAULT_ICON_VIEW, ICON_VIEW_SCHEMA, IconRenderConfig, IconView } from "@xrf/ipc/types/xrf-icon-renderer";
import {
  RENDER_DEFAULT_OBJECT_LOOK,
  RENDER_OBJECT_LOOK_SCHEMA,
  RenderObjectLight,
  RenderObjectLook,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { clamp } from "@xrf/math";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import { listRenderNumberFieldPaths, TRenderFeaturePath } from "@/core/render/lib/settings/schema/render-feature-path";
import { IRenderNumberField } from "@/core/render/lib/settings/schema/render-setting-field";
import { TRenderSettingSchema } from "@/core/render/lib/settings/schema/render-setting-schema";
import { TSettled } from "@/core/render/lib/settings/schema/render-settled";

/**
 * Light placed around the icon's picture, not its model, so turning the model keeps the light in place.
 */
export type TIconLight = TSettled<RenderObjectLight>;

/**
 * View of an icon: how the model is turned towards the viewer and how it fills the picture.
 */
export type TIconView = TSettled<IconView>;

/**
 * Lighting and tone of an icon.
 */
export type TIconLook = TSettled<RenderObjectLook>;

/**
 * Colour of a light, each channel from 0 to 1.
 */
export type TIconColor = TIconLight["color"];

/**
 * Role of a light in a look.
 */
export type TIconLightRole = "fill" | "key" | "rim";

/**
 * View and look of an icon, without its model or picture size.
 */
export interface IIconSettings extends TIconView {
  look: TIconLook;
}

/**
 * Delay from an edit to drawing its icon, in milliseconds, since drawing is too slow to follow a drag.
 */
const ICON_EDIT_REST: number = 250;

/**
 * Waits until an edit of an icon has rested long enough to draw it.
 */
export function restIconEdit(): Promise<void> {
  return new Promise<void>((resolve) => setTimeout(resolve, ICON_EDIT_REST));
}

/**
 * Schema of the icon settings, with the limits the renderers hold them to.
 */
export const ICON_SETTINGS_SCHEMA: TRenderSettingSchema<IIconSettings> = {
  ...(ICON_VIEW_SCHEMA as unknown as TRenderSettingSchema<TIconView>),
  look: RENDER_OBJECT_LOOK_SCHEMA as unknown as TRenderSettingSchema<TIconLook>,
};

/**
 * Path of every number among the settings, by which its slider finds its default.
 */
const PATHS: ReadonlyMap<IRenderNumberField, TRenderFeaturePath> = listRenderNumberFieldPaths(ICON_SETTINGS_SCHEMA);

function toLightLimits({
  angle,
  elevation,
  intensity,
}: TRenderSettingSchema<TIconLight>): Record<"angle" | "elevation" | "intensity", IRenderLimits> {
  return {
    angle: toRenderLimits(angle, 1, PATHS),
    elevation: toRenderLimits(elevation, 1, PATHS),
    intensity: toRenderLimits(intensity, 0.1, PATHS),
  };
}

/**
 * Range and step of each numeric setting.
 */
export const ICON_LIMITS = {
  fieldOfView: toRenderLimits(ICON_SETTINGS_SCHEMA.fieldOfView, 1, PATHS),
  look: {
    ambientIntensity: toRenderLimits(ICON_SETTINGS_SCHEMA.look.ambientIntensity, 0.05, PATHS),
    bounce: toRenderLimits(ICON_SETTINGS_SCHEMA.look.bounce, 0.05, PATHS),
    contrast: toRenderLimits(ICON_SETTINGS_SCHEMA.look.contrast, 0.05, PATHS),
    fill: toLightLimits(ICON_SETTINGS_SCHEMA.look.fill),
    glow: toRenderLimits(ICON_SETTINGS_SCHEMA.look.glow, 0.1, PATHS),
    key: toLightLimits(ICON_SETTINGS_SCHEMA.look.key),
    occlusionRadius: toRenderLimits(ICON_SETTINGS_SCHEMA.look.occlusionRadius, 0.01, PATHS),
    occlusionStrength: toRenderLimits(ICON_SETTINGS_SCHEMA.look.occlusionStrength, 0.05, PATHS),
    reflections: toRenderLimits(ICON_SETTINGS_SCHEMA.look.reflections, 0.05, PATHS),
    rim: toLightLimits(ICON_SETTINGS_SCHEMA.look.rim),
    saturation: toRenderLimits(ICON_SETTINGS_SCHEMA.look.saturation, 0.05, PATHS),
    sharpness: toRenderLimits(ICON_SETTINGS_SCHEMA.look.sharpness, 0.05, PATHS),
  },
  margin: toRenderLimits(ICON_SETTINGS_SCHEMA.margin, 0.01, PATHS),
  pitch: toRenderLimits(ICON_SETTINGS_SCHEMA.pitch, 1, PATHS),
  roll: toRenderLimits(ICON_SETTINGS_SCHEMA.roll, 1, PATHS),
  yaw: toRenderLimits(ICON_SETTINGS_SCHEMA.yaw, 1, PATHS),
} as const;

/**
 * Clamps a typed colour to the renderer's bounds, so the shown colour is the drawn one.
 *
 * @param color - Red, green and blue, any of which may be out of bounds.
 * @returns The clamped colour.
 */
export function toIconColor(color: ReadonlyArray<number>): TIconColor {
  const { max, min } = ICON_SETTINGS_SCHEMA.look.ambientColor;
  const [red, green, blue] = color;

  return [clamp(red, min, max), clamp(green, min, max), clamp(blue, min, max)];
}

/**
 * Copies icon settings without reflections and sharpness, to compare the icon against.
 */
export function toUnfinishedIcon<T extends IIconSettings>(settings: T): T {
  return { ...settings, look: { ...settings.look, reflections: 0, sharpness: 0 } };
}

/**
 * Name of a setting of the view or of the look.
 */
type TIconSettingKey = keyof TIconView | keyof TIconLook;

/**
 * Name of each setting in a change description, as in an Undo label.
 */
const ICON_SETTING_NAMES: Record<TIconSettingKey, string> = {
  ambientColor: "ambient colour",
  ambientIntensity: "ambient light",
  bounce: "bounce",
  colorSpace: "colour space",
  contrast: "contrast",
  displayTransform: "display transform",
  fieldOfView: "lens",
  fill: "fill light",
  glow: "glow",
  key: "key light",
  margin: "margin",
  occlusionRadius: "occlusion reach",
  occlusionStrength: "occlusion",
  pitch: "pitch",
  reflections: "reflections",
  rim: "rim light",
  roll: "roll",
  saturation: "saturation",
  sharpness: "sharpness",
  yaw: "yaw",
};

/**
 * Names what changed between two icon settings.
 *
 * @param from - Settings before the change.
 * @param to - Settings after the change.
 * @returns Name of the one changed setting, "look" for several of the look, else "icon".
 */
export function describeIconChange(from: IIconSettings, to: IIconSettings): string {
  function isLook(key: TIconSettingKey): key is keyof TIconLook {
    return key in to.look;
  }

  const changed: Array<TIconSettingKey> = (Object.keys(ICON_SETTING_NAMES) as Array<TIconSettingKey>).filter(
    (key: TIconSettingKey) => (isLook(key) ? !comparer.structural(from.look[key], to.look[key]) : from[key] !== to[key])
  );

  if (changed.length === 1) {
    return ICON_SETTING_NAMES[changed[0]];
  }

  return changed.every(isLook) ? "look" : "icon";
}

/**
 * Default icon settings, a rifle's, for a model that belongs to no item.
 */
export const DEFAULT_ICON_SETTINGS: IIconSettings = {
  ...(DEFAULT_ICON_VIEW as TIconView),
  look: RENDER_DEFAULT_OBJECT_LOOK as TIconLook,
};

/**
 * Picks the editable settings out of an item's icon configuration.
 */
export function toIconSettings(render: IconRenderConfig): IIconSettings {
  return { ...(render.view as TIconView), look: render.look as TIconLook };
}

/**
 * Builds an item's icon configuration from edited settings.
 *
 * @param settings - View and look of the icon.
 * @param model - Hidden bones, and the model when it is not the item's own.
 * @returns The icon configuration.
 */
export function toIconRender(
  settings: IIconSettings,
  model: Pick<IconRenderConfig, "hiddenBones" | "visual">
): IconRenderConfig {
  const { fieldOfView, look, margin, pitch, roll, yaw } = settings;

  return {
    hiddenBones: model.hiddenBones,
    // The contract's type differs only in not marking its colours read-only.
    look: look as RenderObjectLook,
    view: { fieldOfView, margin, pitch, roll, yaw },
    visual: model.visual,
  };
}
