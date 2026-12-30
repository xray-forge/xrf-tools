import {
  SCENE_HELPER_TOOLS,
  SceneHelperToolEntry,
  SceneObjectId,
  SceneToolKind,
} from "@xrf/ipc/types/xrf-editor-levels";
import { RenderHelperOptions } from "@xrf/ipc/types/xrf-renderer-contract";
import { isRecord, Nullable } from "@xrf/types";

import { NO_NATIVE_HELPERS } from "@/core/render/lib/native/contract/native-view-options";
import { toSceneRenderId, toSceneRenderIds } from "@/tools/xray-level-editor/lib/render/scene-render-id";

/**
 * Helpers drawn for objects without geometry, stored as a preference.
 */
export interface ILevelEditorHelperOptions {
  /** Main switch; the tools keep their own switches while it is off. */
  isShown: boolean;
  /** Switch of each tool with helpers; a missing tool uses the helper table's default. */
  tools: Partial<Record<SceneToolKind, boolean>>;
}

/**
 * Change to the helper switch of one tool.
 */
export interface ILevelEditorHelperToolChange {
  tool: SceneToolKind;
  isOn: boolean;
}

/**
 * Reason a tool's helper switch is disabled while helpers are off.
 */
export const LEVEL_EDITOR_HELPERS_OFF_REASON: string = "Helpers are off: turn them on above";

/**
 * Default options: helpers on, with each tool's default from the helper table.
 *
 * A scene of only spawn points, ways and similar objects then opens with something to see.
 */
export const DEFAULT_LEVEL_EDITOR_HELPER_OPTIONS: ILevelEditorHelperOptions = { isShown: true, tools: {} };

/**
 * Finds a tool's entry in the helper table, or null for a tool without helpers.
 */
export function getSceneHelperTool(tool: SceneToolKind): Nullable<SceneHelperToolEntry> {
  return SCENE_HELPER_TOOLS.find((entry: SceneHelperToolEntry) => entry.tool === tool) ?? null;
}

/**
 * Returns whether a tool's helper switch is on, regardless of the main switch; false for a tool without helpers.
 */
export function isLevelEditorHelperOn(options: ILevelEditorHelperOptions, tool: SceneToolKind): boolean {
  return options.tools[tool] ?? getSceneHelperTool(tool)?.isHelpedByDefault ?? false;
}

/**
 * Validates stored options, using the default for a missing switch and dropping tools without helpers.
 *
 * @param stored - Parsed stored options, or null when none were stored.
 */
export function toLevelEditorHelperOptions(stored: unknown): ILevelEditorHelperOptions {
  if (!isRecord(stored)) {
    return DEFAULT_LEVEL_EDITOR_HELPER_OPTIONS;
  }

  const tools: Record<string, unknown> = isRecord(stored.tools) ? stored.tools : {};

  return {
    isShown: typeof stored.isShown === "boolean" ? stored.isShown : DEFAULT_LEVEL_EDITOR_HELPER_OPTIONS.isShown,
    tools: Object.fromEntries(
      SCENE_HELPER_TOOLS.filter((entry: SceneHelperToolEntry) => typeof tools[entry.tool] === "boolean").map(
        (entry: SceneHelperToolEntry) => [entry.tool, tools[entry.tool]]
      )
    ),
  };
}

/**
 * Scene objects whose helpers are drawn differently.
 */
export interface ILevelEditorHelperTargets {
  /** Selected object, drawn lifted and never faded; null for none. */
  selected: Nullable<SceneObjectId>;
  /** Hidden objects, whose helpers are not drawn. */
  hidden: ReadonlyArray<SceneObjectId>;
  /** Object under the pointer, drawn lifted; null for none. */
  hovered: Nullable<SceneObjectId>;
}

/**
 * Targets with no object selected, hovered or hidden.
 */
export const NO_LEVEL_EDITOR_HELPER_TARGETS: ILevelEditorHelperTargets = { hidden: [], hovered: null, selected: null };

/**
 * Converts the options to the renderer's: a `kind` bit per switched tool and the targets as render ids.
 *
 * The look stays at every view's default.
 */
export function toLevelEditorHelperRenderOptions(
  options: ILevelEditorHelperOptions,
  targets: ILevelEditorHelperTargets = NO_LEVEL_EDITOR_HELPER_TARGETS
): RenderHelperOptions {
  const { selected, hidden, hovered } = targets;

  return {
    ...NO_NATIVE_HELPERS,
    hidden: toSceneRenderIds(hidden),
    hovered: hovered ? toSceneRenderId(hovered) : null,
    isShown: options.isShown,
    kinds: SCENE_HELPER_TOOLS.reduce(
      (bits: number, entry: SceneHelperToolEntry) =>
        isLevelEditorHelperOn(options, entry.tool) ? (bits | (1 << entry.kind)) >>> 0 : bits,
      0
    ),
    selected: selected ? toSceneRenderIds([selected]) : [],
  };
}
