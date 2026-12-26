/**
 * Every local storage key the application writes.
 *
 * Keep them in this module: the Settings storage section groups stored keys by their namespace.
 */

import { buildStorageKey, EStorageNamespace } from "@/core/storage/namespace";

/**
 * Colour scheme the application opens in: `light`, `dark` or `system`.
 */
export const THEME_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "theme");
/**
 * Whether developer mode shows traces and captured runtime errors.
 */
export const DEV_MODE_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "dev-mode");
/**
 * View of the tools in the root catalog.
 */
export const CATALOG_VIEW_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "catalog-view");
/**
 * Age and size limits of the application's caches, as JSON.
 */
export const APP_CACHE_POLICY_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "app-cache-policy");
/**
 * Whether IPC payloads are weighed.
 */
export const IPC_PROFILING_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "ipc-profiling");
/**
 * Frame rate limit of every viewport, in frames per second.
 */
export const FRAME_RATE_LIMIT_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "frame-rate-limit");
/**
 * Engine chosen for each game root instead of detection, by root, as JSON.
 */
export const ENGINE_CHOICES_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "engine-choices");
/**
 * Whether every viewport waits for the display's refresh.
 */
export const VSYNC_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "vsync");
/**
 * Whether every viewport times its passes on the GPU.
 */
export const GPU_TIMED_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "gpu-timed");

/**
 * Renderer preset and the changes on top of it, as JSON.
 */
export const RENDERER_FEATURES_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "renderer-features");

/**
 * Graphics API every viewport draws with.
 */
export const RENDER_BACKEND_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "render-backend");
/**
 * GPU every viewport draws on, as JSON; absent for the automatic choice.
 */
export const RENDER_GPU_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "render-gpu");
/**
 * Output resolution of every viewport, separate from its size on screen.
 */
export const RENDER_RESOLUTION_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "render-resolution");
/**
 * Scale of the automatic output resolution, as a share of the viewport's width and height.
 */
export const RENDER_OUTPUT_SCALE_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "render-output-scale"
);
/**
 * Camera and input settings of the level viewer, as JSON.
 */
export const LEVEL_CAMERA_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-camera");
/**
 * Renderer features the level viewer overrides, as JSON.
 */
export const LEVEL_FEATURES_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-features");
/**
 * Helpers the level viewer draws over level objects, as JSON.
 */
export const LEVEL_HELPERS_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-helpers");
/**
 * Console profile choice of the level viewer, as JSON.
 */
export const LEVEL_CONSOLE_PROFILE_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-look");
/**
 * Last weather playback of each level, by level, as JSON.
 */
export const LEVEL_WEATHER_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-weather");
/**
 * Helpers the level editor draws over scene objects, by tool, as JSON.
 */
export const LEVEL_EDITOR_HELPERS_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "level-editor-helpers"
);
/**
 * Whether the level editor draws surfaces the game never draws, kept only for collision or shadows.
 */
export const LEVEL_EDITOR_COLLISION_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "level-editor-collision"
);
/**
 * Whether the level editor draws surfaces with the SDK's marker textures, which a player never sees.
 */
export const LEVEL_EDITOR_EDITOR_ONLY_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "level-editor-editor-only"
);

/**
 * Backdrop of a model's inventory icon in the visuals explorer.
 */
export const VISUAL_ICON_BACKDROP_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "visual-icon-backdrop"
);

/**
 * Rotation, lighting and size of a model's inventory icon in the visuals explorer, as JSON.
 */
export const VISUAL_ICON_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "visual-icon");

/**
 * Chords the user bound, by command id, as JSON.
 */
export const KEYBINDS_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "keybinds");

/**
 * Builds the key of a form field's value.
 *
 * @param tool - Tool the field belongs to.
 * @param id - Field name within that tool.
 * @returns The storage key.
 */
export function getFieldValueStorageKey(tool: string, id: string): string {
  return buildStorageKey(EStorageNamespace.FORM, tool, id);
}

/**
 * Builds the key of a form field's recent values.
 *
 * @param tool - Tool the field belongs to.
 * @param id - Field name within that tool.
 * @returns The storage key.
 */
export function getFieldRecentsStorageKey(tool: string, id: string): string {
  return buildStorageKey(EStorageNamespace.FORM_RECENTS, tool, id);
}

/**
 * Builds the key of a side panel's width.
 *
 * @param side - Side the panel is docked to.
 * @returns The storage key.
 */
export function getPanelWidthStorageKey(side: string): string {
  return buildStorageKey(EStorageNamespace.PANELS, side, "width");
}

/**
 * Builds the key of the panel selected on a side.
 *
 * @param side - Side the panel is docked to.
 * @param scope - Surface the selection applies to, such as a tool.
 * @returns The storage key.
 */
export function getPanelSelectionStorageKey(side: string, scope: string): string {
  return buildStorageKey(EStorageNamespace.PANELS, side, scope);
}
