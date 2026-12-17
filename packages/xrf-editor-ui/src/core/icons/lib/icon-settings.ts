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

/** A light standing about the icon's picture rather than its model, so turning the model keeps the light in place. */
export type TIconLight = TSettled<RenderObjectLight>;

/** How a model is turned towards its icon's viewer, and how it fills the picture. */
export type TIconView = TSettled<IconView>;

/** How an icon is lit and developed. */
export type TIconLook = TSettled<RenderObjectLook>;

/** A light's colour, each channel zero to one. */
export type TIconColor = TIconLight["color"];

/** The lights of a look, by what each is for. */
export type TIconLightRole = "fill" | "key" | "rim";

/** Everything that decides an icon beside the model it is of, how that stands and how large the picture is. */
export interface IIconSettings extends TIconView {
  look: TIconLook;
}

/** Milliseconds an edit rests before its icon is drawn: drawing one is too slow to follow a drag. */
export const ICON_EDIT_REST: number = 250;

/** What the settings take, as the renderers describe and hold them. */
export const ICON_SETTINGS_SCHEMA: TRenderSettingSchema<IIconSettings> = {
  ...(ICON_VIEW_SCHEMA as unknown as TRenderSettingSchema<TIconView>),
  look: RENDER_OBJECT_LOOK_SCHEMA as unknown as TRenderSettingSchema<TIconLook>,
};

/** Every number by its place among the settings, which its slider finds its default by. */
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

/** The bounds each value is offered between, and the step it moves by. */
export const ICON_LIMITS = {
  fieldOfView: toRenderLimits(ICON_SETTINGS_SCHEMA.fieldOfView, 1, PATHS),
  look: {
    ambientIntensity: toRenderLimits(ICON_SETTINGS_SCHEMA.look.ambientIntensity, 0.05, PATHS),
    bounce: toRenderLimits(ICON_SETTINGS_SCHEMA.look.bounce, 0.05, PATHS),
    contrast: toRenderLimits(ICON_SETTINGS_SCHEMA.look.contrast, 0.05, PATHS),
    fill: toLightLimits(ICON_SETTINGS_SCHEMA.look.fill),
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
 * @param color - A colour as typed, a channel of which may be past the brightest.
 * @returns It within the bounds the renderer holds it to, so what is shown is what is drawn.
 */
export function toIconColor(color: ReadonlyArray<number>): TIconColor {
  const { max, min } = ICON_SETTINGS_SCHEMA.look.ambientColor;
  const [red, green, blue] = color;

  return [clamp(red, min, max), clamp(green, min, max), clamp(blue, min, max)];
}

/**
 * @param settings - How an icon is drawn.
 * @returns The same without the effects finishing it, to judge them against.
 */
export function toUnfinishedIcon<T extends IIconSettings>(settings: T): T {
  return { ...settings, look: { ...settings.look, reflections: 0, sharpness: 0 } };
}

/** A rifle's, for a model that is no item's. */
export const DEFAULT_ICON_SETTINGS: IIconSettings = {
  ...(DEFAULT_ICON_VIEW as TIconView),
  look: RENDER_DEFAULT_OBJECT_LOOK as TIconLook,
};

/**
 * @param render - How an item's icon is drawn.
 * @returns What of it the settings change.
 */
export function toIconSettings(render: IconRenderConfig): IIconSettings {
  return { ...(render.view as TIconView), look: render.look as TIconLook };
}

/**
 * @param settings - How an icon is turned and lit.
 * @param model - What is drawn of which model: the bones left out, and the model where it is not the item's own.
 * @returns How its item's icon is drawn.
 */
export function toIconRender(
  settings: IIconSettings,
  model: Pick<IconRenderConfig, "hiddenBones" | "visual">
): IconRenderConfig {
  const { fieldOfView, look, margin, pitch, roll, yaw } = settings;

  return {
    hiddenBones: model.hiddenBones,
    // The contract's own type, whose colours are only not marked read-only.
    look: look as RenderObjectLook,
    view: { fieldOfView, margin, pitch, roll, yaw },
    visual: model.visual,
  };
}
