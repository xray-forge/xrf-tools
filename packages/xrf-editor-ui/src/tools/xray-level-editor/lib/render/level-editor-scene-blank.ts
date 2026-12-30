import {
  ESceneToolKind,
  SceneDrawDescription,
  SceneHelpersDescription,
  SceneHelperToolCount,
  SceneObjectsOutline,
  SceneObjectToolOutline,
} from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";

import {
  ILevelEditorHelperOptions,
  isLevelEditorHelperOn,
} from "@/tools/xray-level-editor/lib/helpers/level-editor-helper-options";

/**
 * Reason an open scene draws nothing.
 */
export enum ELevelEditorSceneBlank {
  /** No object tool holds an object. */
  EMPTY = "empty",
  /** The scene places library objects, but none is drawn and no object has a helper. */
  NOTHING_FOUND = "nothing-found",
  /** The scene holds only objects without a model or helper, such as sectors and groups. */
  NOTHING_DRAWN = "nothing-drawn",
  /** The scene draws only helpers, and all of them are switched off. */
  HELPERS_HIDDEN = "helpers-hidden",
}

/**
 * Finds the reason the open scene draws nothing.
 *
 * @returns The reason, or null while a part is unread or when the scene draws an object or a helper.
 */
export function toLevelEditorSceneBlank(
  objects: Nullable<SceneObjectsOutline>,
  drawing: Nullable<SceneDrawDescription>,
  helpers: Nullable<SceneHelpersDescription>,
  shown: ILevelEditorHelperOptions
): Nullable<ELevelEditorSceneBlank> {
  if (!objects || !drawing || !helpers || drawing.bounds) {
    return null;
  }

  if (helpers.tools.length) {
    const isHelped: boolean =
      shown.isShown &&
      helpers.tools.some((counted: SceneHelperToolCount) => isLevelEditorHelperOn(shown, counted.tool));

    return isHelped ? null : ELevelEditorSceneBlank.HELPERS_HIDDEN;
  }

  const placed: number =
    objects.tools.find((tool: SceneObjectToolOutline) => tool.tool === ESceneToolKind.SCENE_OBJECT)?.objects.length ??
    0;

  if (placed) {
    return ELevelEditorSceneBlank.NOTHING_FOUND;
  }

  return objects.tools.some((tool: SceneObjectToolOutline) => tool.objects.length)
    ? ELevelEditorSceneBlank.NOTHING_DRAWN
    : ELevelEditorSceneBlank.EMPTY;
}
