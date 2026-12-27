// Auto-generated rust bindings. Do not edit it manually.

import { Item } from "#/types/xrf-item";
import { RenderObjectLook } from "#/types/xrf-renderer-contract";
import { SettingNode } from "#/types/xrf-setting-schema";
import { XrayLogicalPath } from "#/types/xrf-vfs";

/** Returns the default density, in pixels per cell side. */
export const DEFAULT_ICON_DENSITY: number = 200;

/** Returns the view of a model that belongs to no item. */
export const DEFAULT_ICON_VIEW: IconView = { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 };

/** Returns the densities offered, in pixels per cell side. */
export const ICON_DENSITIES: Array<number> = [50, 100, 200];

/** Returns the presets offered, the default first. */
export const ICON_PRESETS: Array<IconPresetEntry> = [
  {
    label: "Neutral",
    look: {
      ambientColor: [1.0, 1.0, 1.0],
      ambientIntensity: 0.8,
      bounce: 1.0,
      colorSpace: "linear",
      contrast: 1.0,
      displayTransform: "agx",
      fill: { angle: 180.0, color: [1.0, 1.0, 1.0], elevation: 30.0, intensity: 0.0 },
      glow: 1.0,
      key: { angle: 125.0, color: [1.0, 1.0, 1.0], elevation: 36.0, intensity: 1.5 },
      occlusionRadius: 0.06,
      occlusionStrength: 1.0,
      reflections: 1.0,
      rim: { angle: -35.0, color: [1.0, 1.0, 1.0], elevation: 5.0, intensity: 1.8 },
      saturation: 1.0,
      sharpness: 0.0,
    },
    preset: "neutral",
  },
  {
    label: "Warm",
    look: {
      ambientColor: [1.0, 1.0, 1.0],
      ambientIntensity: 0.8,
      bounce: 1.0,
      colorSpace: "linear",
      contrast: 1.0,
      displayTransform: "agx",
      fill: { angle: 180.0, color: [1.0, 1.0, 1.0], elevation: 30.0, intensity: 0.0 },
      glow: 1.0,
      key: { angle: 125.0, color: [1.0, 1.0, 1.0], elevation: 36.0, intensity: 1.5 },
      occlusionRadius: 0.06,
      occlusionStrength: 1.0,
      reflections: 1.0,
      rim: { angle: -35.0, color: [1.0, 0.7, 0.4], elevation: 5.0, intensity: 2.4 },
      saturation: 1.35,
      sharpness: 0.0,
    },
    preset: "warm",
  },
  {
    label: "Dark metal",
    look: {
      ambientColor: [1.0, 1.0, 1.0],
      ambientIntensity: 1.0,
      bounce: 1.0,
      colorSpace: "linear",
      contrast: 1.1,
      displayTransform: "agx",
      fill: { angle: 180.0, color: [1.0, 1.0, 1.0], elevation: 30.0, intensity: 0.0 },
      glow: 1.0,
      key: { angle: 125.0, color: [1.0, 1.0, 1.0], elevation: 36.0, intensity: 2.4 },
      occlusionRadius: 0.06,
      occlusionStrength: 1.0,
      reflections: 1.0,
      rim: { angle: -35.0, color: [1.0, 0.7, 0.4], elevation: 5.0, intensity: 3.6 },
      saturation: 1.25,
      sharpness: 0.0,
    },
    preset: "darkMetal",
  },
];

/** Returns the schema of the icon view settings, with their bounds. */
export const ICON_VIEW_SCHEMA: SettingNode = {
  fieldOfView: {
    about: "Field of view in degrees; 0 is orthographic.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 60.0,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  margin: {
    about: "Share of the picture left empty along each edge.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 0.25,
    min: 0.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  pitch: {
    about: "Angle of the camera above the model, in degrees.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 90.0,
    min: -90.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  roll: {
    about: "Counter-clockwise rotation of the model in the picture, in degrees.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 180.0,
    min: -180.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
  yaw: {
    about: "Angle of the camera around the model, in degrees.",
    isInteger: false,
    isTuning: false,
    kind: "number",
    max: 180.0,
    min: -180.0,
    none: null,
    recommended: null,
    wastedAbove: null,
  },
};

/** Look that an icon starts from. */
export enum EIconPreset {
  /** The renderer's default: white light, which keeps the colours of the textures. */
  NEUTRAL = "neutral",
  /** Orange rim light and richer colours. It suits grey metal, but reddens skin and cloth. */
  WARM = "warm",
  /** Warm look with stronger light and a brighter rim, for blackened metal and dark wood. It bleaches pale models. */
  DARK_METAL = "darkMetal",
}

/** Every `EIconPreset` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type IconPreset = `${EIconPreset}`;

/** Preset with its name, label and look. */
export type IconPresetEntry = {
  preset: IconPreset;
  label: string;
  look: RenderObjectLook;
};

/**
 * Settings that draw an item's icon from a model, as written in the section the item names (`inv_icon_render`).
 *
 * Every key is optional, and a missing one keeps the value it had before the section was read:
 *
 * - each setting of [`IconView`] in snake case (`yaw`, `field_of_view`);
 * - `look`, the starting preset, then each setting of [`RenderObjectLook`], with a light's name before its own
 *   (`contrast`, `rim_intensity`);
 * - `visual`, a model to draw instead of the item's own;
 * - `hide_bones`, a comma-separated list of bones to hide with every bone under them.
 */
export type IconRenderConfig = {
  view: IconView;
  look: RenderObjectLook;
  visual: XrayLogicalPath | null;
  hiddenBones: Array<string>;
};

/** Camera angle on a model, and its framing in the icon. */
export type IconView = {
  /** Angle of the camera around the model, in degrees. */
  yaw: number | null;
  /** Angle of the camera above the model, in degrees. */
  pitch: number | null;
  /** Counter-clockwise rotation of the model in the picture, in degrees. */
  roll: number | null;
  /** Field of view in degrees; 0 is orthographic. */
  fieldOfView: number | null;
  /** Share of the picture left empty along each edge. */
  margin: number | null;
};

/** Item with the settings that draw its icon from a model. */
export type ItemIconSettings = {
  item: Item;
  /** Settings from the item's configs; equal to `standard` when they set nothing or keep the icon from being drawn. */
  configured: IconRenderConfig;
  /** Settings of any item with the same category and model, including what the configs set for the category. */
  standard: IconRenderConfig;
  /**
   * Sections the item inherits its render from, nearest first; changing the render of one of them changes this item
   * too. Empty when the item names its own render.
   */
  follows: Array<string>;
};

/** New icon settings of an item, with the ones they replace. */
export type ItemRenderChange = {
  /** Section that declares the item. */
  section: string;
  /** Settings the configs held when they were read; the change is refused when they hold others by now. */
  read: IconRenderConfig;
  render: IconRenderConfig;
};
