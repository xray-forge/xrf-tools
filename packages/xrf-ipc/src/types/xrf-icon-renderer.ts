// Auto-generated rust bindings. Do not edit it manually.

import { ItemCategory } from "#/types/xrf-item";
import { RenderObjectLook } from "#/types/xrf-renderer-contract";
import { SettingNode } from "#/types/xrf-setting-schema";
import { XrayLogicalPath } from "#/types/xrf-vfs";

/** Pixels a cell is drawn with unless asked otherwise. */
export const DEFAULT_ICON_DENSITY: number = 100;

/** The view of a model that is no item's. */
export const DEFAULT_ICON_VIEW: IconView = { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 };

/** Pixels a cell is offered to be drawn with on each side. */
export const ICON_DENSITIES: Array<number> = [50, 100, 200];

/** The looks offered to start from, the default first. */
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

/** How each kind of item is turned until one is given a view of its own. */
export const ICON_VIEWS: Array<IconViewEntry> = [
  { category: "artefacts", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "artefactContainers", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "food", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "drink", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "medicine", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "devices", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "tools", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "repair", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "parts", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "miscellaneous", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "notes", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "quest", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "upgrades", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "helmets", view: { fieldOfView: 24.0, margin: 0.04, pitch: 45.0, roll: 0.0, yaw: 180.0 } },
  { category: "attachments", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "outfitsLight", view: { fieldOfView: 24.0, margin: 0.04, pitch: 10.0, roll: 0.0, yaw: 0.0 } },
  { category: "outfitsMedium", view: { fieldOfView: 24.0, margin: 0.04, pitch: 10.0, roll: 0.0, yaw: 0.0 } },
  { category: "outfitsHeavy", view: { fieldOfView: 24.0, margin: 0.04, pitch: 10.0, roll: 0.0, yaw: 0.0 } },
  { category: "ammo", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "melee", view: { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: -68.0 } },
  { category: "pistols", view: { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 } },
  { category: "shotguns", view: { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 } },
  { category: "smg", view: { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 } },
  { category: "rifles", view: { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 } },
  { category: "sniperRifles", view: { fieldOfView: 24.0, margin: 0.04, pitch: 14.0, roll: 0.0, yaw: 112.0 } },
  { category: "explosives", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "weaponAddons", view: { fieldOfView: 24.0, margin: 0.04, pitch: 0.0, roll: 0.0, yaw: 90.0 } },
  { category: "weaponsMiscellaneous", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
  { category: "other", view: { fieldOfView: 24.0, margin: 0.04, pitch: 30.0, roll: 0.0, yaw: 30.0 } },
];

/** How an icon's model may be turned, and between which bounds. */
export const ICON_VIEW_SCHEMA: SettingNode = {
  fieldOfView: {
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

/** A look to start an icon from. */
export enum EIconPreset {
  /** The renderer's own: white light, under which a texture keeps its own colours. */
  NEUTRAL = "neutral",
  /** An orange edge and richer colours, which set grey metal off and redden skin or cloth. */
  WARM = "warm",
  /**
   * Blackened metal and dark wood: the warm look under harder light, with a brighter edge, which would bleach anything
   * pale.
   */
  DARK_METAL = "darkMetal",
}

/** Every `EIconPreset` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type IconPreset = `${EIconPreset}`;

/** Preset table row: what every view calls a preset, and the look it starts from. */
export type IconPresetEntry = {
  preset: IconPreset;
  label: string;
  look: RenderObjectLook;
};

/**
 * How a config draws an item's icon from a model, as the section the item names (`inv_icon_render`) says it. Every key
 * may be left out, and what it decides then stays as it was before the section was read:
 *
 * - each of [`IconView`]'s settings in snake case (`yaw`, `field_of_view`);
 * - `look`, the preset the look starts from, then each of [`RenderObjectLook`]'s settings, a light's after its name
 *   (`contrast`, `rim_intensity`);
 * - `visual`, the model drawn in place of the one the item lies in the world as;
 * - `hide_bones`, the bones left out with all that hangs from them, comma-separated.
 */
export type IconRenderConfig = {
  view: IconView;
  look: RenderObjectLook;
  visual: XrayLogicalPath | null;
  hiddenBones: Array<string>;
};

/** How a model is turned towards an icon's viewer, and how it fills the picture. */
export type IconView = {
  /** Degrees the viewer stands around the model. */
  yaw: number | null;
  /** Degrees the viewer stands above it. */
  pitch: number | null;
  /** Degrees it is turned counter-clockwise on the picture. */
  roll: number | null;
  /** Degrees of the lens, zero for parallel rays. */
  fieldOfView: number | null;
  /** The share of the picture kept empty along each edge. */
  margin: number | null;
};

/** Icon view table row: how a kind of item is turned until one is given a view of its own. */
export type IconViewEntry = {
  category: ItemCategory;
  view: IconView;
};
