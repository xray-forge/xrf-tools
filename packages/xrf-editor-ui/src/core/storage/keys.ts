/**
 * Every local storage key this application writes.
 *
 * One module rather than a literal spelled where each key is used, because two surfaces have to agree about the whole
 * space rather than about one key at a time: the Settings storage section groups what is stored, and a key classified
 * by a second list that has to be kept in step is how four keys in three naming styles got here before. Kept together
 * for the same reason - split by namespace, the inventory would answer "which file declares the volume key?" instead
 * of reading at a glance.
 */

import { buildStorageKey, EStorageNamespace } from "@/core/storage/namespace";

/** Colour scheme the application opens in - `light`, `dark` or `system`. */
export const THEME_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "theme");
/** Whether dev traces and captured runtime errors are surfaced. */
export const DEV_MODE_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "dev-mode");
/** How the root catalog draws its tools. */
export const CATALOG_VIEW_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "catalog-view");
/** How long the application's caches keep what goes unused, and how much they keep at most, as JSON. */
export const APP_CACHE_POLICY_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "app-cache-policy");
/** Whether IPC payloads are weighed. */
export const IPC_PROFILING_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "ipc-profiling");
/** Frames a second a viewport is allowed to draw. */
export const FRAME_RATE_LIMIT_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "frame-rate-limit");
/** Which engine each game root is read as where it was told rather than left to detection, by root, as JSON. */
export const ENGINE_CHOICES_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "engine-choices");
/** Whether every viewport's frames wait for the display's refresh. */
export const VSYNC_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "vsync");
/** Whether every viewport times its passes on the GPU. */
export const GPU_TIMED_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "gpu-timed");

/** The renderer's preset and what was changed on top of it, as JSON. */
export const RENDERER_FEATURES_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "renderer-features");

/** Which graphics API every viewport draws with. */
export const RENDER_BACKEND_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "render-backend");
/** Which GPU every viewport draws on, as JSON; absent for the automatic one. */
export const RENDER_GPU_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "render-gpu");
/** How many pixels every viewport draws, whatever size it is shown at. */
export const RENDER_RESOLUTION_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "render-resolution");
/** The share of the viewport's sides an automatic resolution resolves at. */
export const RENDER_OUTPUT_SCALE_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "render-output-scale"
);
/** How the level viewer's camera sees and answers input, as JSON. */
export const LEVEL_CAMERA_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-camera");
/** What the level viewer sets over the renderer's features for itself, as JSON. */
export const LEVEL_FEATURES_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-features");
/** Which helpers the level viewer draws over its level objects, as JSON. */
export const LEVEL_HELPERS_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-helpers");
/** How the level viewer's look is chosen, as JSON. */
export const LEVEL_CONSOLE_PROFILE_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-look");
/** How each level's weather was last played, by level, as JSON. */
export const LEVEL_WEATHER_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "level-weather");
/** Which helpers the level editor draws over a scene's objects, by tool, as JSON. */
export const LEVEL_EDITOR_HELPERS_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "level-editor-helpers"
);
/** Whether the level editor draws the surfaces the game never draws, kept for collision or shadows alone. */
export const LEVEL_EDITOR_COLLISION_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "level-editor-collision"
);
/** Whether the level editor draws the surfaces dressed in the SDK's marker textures, which a player never sees. */
export const LEVEL_EDITOR_EDITOR_ONLY_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "level-editor-editor-only"
);

/** What the visuals explorer shows a model's inventory icon against. */
export const VISUAL_ICON_BACKDROP_STORAGE_KEY: string = buildStorageKey(
  EStorageNamespace.PREFERENCE,
  "visual-icon-backdrop"
);

/** How the visuals explorer turns, lights and sizes a model's inventory icon, as JSON. */
export const VISUAL_ICON_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "visual-icon");

/** Chords a person bound themselves, as one command id to chords map. */
export const KEYBINDS_STORAGE_KEY: string = buildStorageKey(EStorageNamespace.PREFERENCE, "keybinds");

/**
 * @param tool - Tool the field belongs to.
 * @param id - Field name within that tool.
 * @returns The storage key.
 */
export function getFieldValueStorageKey(tool: string, id: string): string {
  return buildStorageKey(EStorageNamespace.FORM, tool, id);
}

/**
 * @param tool - Tool the field belongs to.
 * @param id - Field name within that tool.
 * @returns The storage key.
 */
export function getFieldRecentsStorageKey(tool: string, id: string): string {
  return buildStorageKey(EStorageNamespace.FORM_RECENTS, tool, id);
}

/**
 * @param side - Side the panel is docked to.
 * @returns The storage key.
 */
export function getPanelWidthStorageKey(side: string): string {
  return buildStorageKey(EStorageNamespace.PANELS, side, "width");
}

/**
 * @param side - Side the panel is docked to.
 * @param scope - What the selection applies to, so two surfaces do not share one answer.
 * @returns The storage key.
 */
export function getPanelSelectionStorageKey(side: string, scope: string): string {
  return buildStorageKey(EStorageNamespace.PANELS, side, scope);
}
