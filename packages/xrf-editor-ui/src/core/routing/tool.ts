import { ComponentType, ReactElement } from "react";

import { IKeybindCommand } from "@/core/commands/lib/command-descriptor";
import { IMenu } from "@/core/routing/menu-descriptor";
// Type-only, since `menu-extension` uses `EToolId` and a value import would create a load cycle.
import type { IMenuExtension } from "@/core/routing/menu-extension";
import { IContainerDefinition } from "@/lib/container/container-definition";

/**
 * Tool id, also used for its directory, route and component names.
 */
export enum EToolId {
  ARCHIVES_EXPLORER = "archives-explorer",
  ARCHIVES_PACKER = "archives-packer",
  ARCHIVES_PATCHER = "archives-patcher",
  ARCHIVES_UNPACKER = "archives-unpacker",
  CHARACTERS_EXPLORER = "characters-explorer",
  CONFIGS_EXPLORER = "configs-explorer",
  CONFIGS_FORMATTER = "configs-formatter",
  CONFIGS_VERIFIER = "configs-verifier",
  DIALOGS_EDITOR = "dialogs-editor",
  EXPORTS_EXPLORER = "exports-explorer",
  INFO_PORTIONS_EXPLORER = "info-portions-explorer",
  LEVEL_VIEWER = "level-viewer",
  LUA_EXPORTS_EXPLORER = "lua-exports-explorer",
  LUA_FORMATTER = "lua-formatter",
  LUA_VERIFIER = "lua-verifier",
  MINIMAP_EDITOR = "minimap-editor",
  SOUNDS_EDITOR = "sounds-editor",
  SOUNDS_EXPLORER = "sounds-explorer",
  SPRITE_DESCRIPTION_EDITOR = "sprite-description-editor",
  SPRITE_DESCRIPTION_PACKER = "sprite-description-packer",
  SPRITE_DESCRIPTION_UNPACKER = "sprite-description-unpacker",
  SPRITE_EQUIPMENT_EDITOR = "sprite-equipment-editor",
  SPRITE_EQUIPMENT_PACKER = "sprite-equipment-packer",
  SPRITE_EQUIPMENT_UNPACKER = "sprite-equipment-unpacker",
  TASKS_EXPLORER = "tasks-explorer",
  TEXTURES_EDITOR = "textures-editor",
  TEXTURES_EXPLORER = "textures-explorer",
  TRANSLATIONS_BUILDER = "translations-builder",
  TRANSLATIONS_EDITOR = "translations-editor",
  TRANSLATIONS_FORMATTER = "translations-formatter",
  TRANSLATIONS_PARSER = "translations-parser",
  TRANSLATIONS_VERIFIER = "translations-verifier",
  WEATHER_EDITOR = "weather-editor",
  XRAY_GAMEDATA_COMPARER = "xray-gamedata-comparer",
  XRAY_GAMEDATA_COMPILER = "xray-gamedata-compiler",
  XRAY_GAMEDATA_DECOMPILER = "xray-gamedata-decompiler",
  XRAY_GAMEDATA_VERIFIER = "xray-gamedata-verifier",
  XRAY_GAME_MATERIALS_EDITOR = "xray-game-materials-editor",
  XRAY_LEVEL_COMPILER = "xray-level-compiler",
  XRAY_LEVEL_DECOMPILER = "xray-level-decompiler",
  XRAY_LEVEL_EDITOR = "xray-level-editor",
  XRAY_LIGHT_ANIMATIONS_EDITOR = "xray-light-animations-editor",
  XRAY_OBJECT_LIBRARY_EDITOR = "xray-object-library-editor",
  XRAY_PARTICLES_EDITOR = "xray-particles-editor",
  XRAY_PARTICLES_EXPLORER = "xray-particles-explorer",
  XRAY_POSTPROCESS_EDITOR = "xray-postprocess-editor",
  XRAY_SHADERS_EDITOR = "xray-shaders-editor",
  XRAY_SHADERS_EXPLORER = "xray-shaders-explorer",
  XRAY_SOUND_ENVIRONMENTS_EDITOR = "xray-sound-environments-editor",
  XRAY_SPAWN_COMPILER = "xray-spawn-compiler",
  XRAY_SPAWN_EDITOR = "xray-spawn-editor",
  XRAY_SPAWN_PACKER = "xray-spawn-packer",
  XRAY_SPAWN_UNPACKER = "xray-spawn-unpacker",
  XRAY_VISUALS_CONVERTER = "xray-visuals-converter",
  XRAY_VISUALS_EDITOR = "xray-visuals-editor",
  XRAY_VISUALS_EXPLORER = "xray-visuals-explorer",
  XRAY_VISUALS_SEQUENCER = "xray-visuals-sequencer",
}

/**
 * Returns the route of a tool from its id.
 *
 * It avoids the catalog, which loads every tool, so a tool can open another without an import cycle.
 */
export function getToolRoute(tool: EToolId): string {
  return `/${tool}`;
}

/**
 * Group a tool belongs to.
 */
export enum EToolGroupId {
  ARCHIVES = "archives",
  CONFIGS = "configs",
  DIALOGS = "dialogs",
  ENVIRONMENT = "environment",
  GAMEDATA = "gamedata",
  GAMEPLAY = "gameplay",
  LEVEL = "level",
  MATERIALS = "materials",
  PARTICLES = "particles",
  SCRIPTS = "scripts",
  SHADERS = "shaders",
  SOUNDS = "sounds",
  SPAWNS = "spawns",
  SPRITES = "sprites",
  TEXTURES = "textures",
  TRANSLATIONS = "translations",
  VISUALS = "visuals",
}

/**
 * Whether a tool is usable yet.
 */
export enum EToolStatus {
  PLANNED = "planned",
  READY = "ready",
}

/**
 * Platform a tool works for, in the order the home screen shows them.
 *
 * The home screen lists each tool under one platform alone.
 */
export enum EToolPlatform {
  /** XRF's own game, with the tools that serve both games. */
  XRF = "xrf",
  /** X-Ray alone: its own files, scripts and gameplay data. */
  XRAY = "xray",
}

/**
 * Help of a tool, beyond its home screen description.
 *
 * It covers nuances and limitations rather than the visible controls. Backticks render as code; no other markup works.
 */
export interface IToolHelp {
  /** Purpose of the tool and when to use it, in a few sentences. */
  summary: string;
  /** Typical use, as ordered steps. */
  workflow?: ReadonlyArray<string>;
  /** Behaviours the screen does not make obvious. */
  nuances?: ReadonlyArray<string>;
  /** Known constraints, and work the tool deliberately leaves out. */
  limitations?: ReadonlyArray<string>;
  /** Tools belonging to the same workflow. */
  relatedTools?: ReadonlyArray<EToolId>;
}

/**
 * Component and service bindings of a tool.
 */
export interface IToolRuntime {
  Component: ComponentType;
  /** Service container of the tool; omit it to use root services only. */
  container?: IContainerDefinition;
}

/**
 * Identity and presentation available before a tool's runtime loads.
 */
export interface IToolMetadata {
  id: EToolId;
  group: EToolGroupId;
  /** Name of the tool, the same everywhere. */
  label: string;
  description: string;
  icon: ReactElement;
  path: string;
  platform: EToolPlatform;
  status: EToolStatus;
  /** Help of the tool, or absent when it has none. */
  help?: IToolHelp;
  /** Commands available inside this tool, except the root ones. */
  keybindCommands?: ReadonlyArray<IKeybindCommand>;
  /** Menus the tool adds between File and Help, in order. */
  menus?: ReadonlyArray<IMenu>;
  /** Sections the tool adds to File or Help while it is open. */
  menuExtensions?: ReadonlyArray<IMenuExtension>;
}

export interface IToolDescriptor extends IToolMetadata, IToolRuntime {
  /** Returns the cached runtime promise, including a failed one. */
  load?: () => Promise<IToolRuntime>;
  /** Loads the runtime ahead of use and resolves even on failure; opening the tool still reports the error. */
  preload?: () => Promise<void>;
}

export interface IToolGroupAccent {
  light: string;
  dark: string;
}

export interface IToolGroup {
  id: EToolGroupId;
  label: string;
  icon: ReactElement;
  accent: IToolGroupAccent;
}
