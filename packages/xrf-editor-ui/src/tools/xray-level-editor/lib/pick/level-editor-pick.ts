import { SceneObjectId, SceneObjectsOutline } from "@xrf/ipc/types/xrf-editor-levels";
import { ERenderLevelHit, RenderLevelHit, RenderSelection } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { toLevelSpawnSelection } from "@/core/level/lib/pick/level-pick-selection";
import { toSceneRenderId, toSceneRenderObject } from "@/tools/xray-level-editor/lib/render/scene-render-id";
import { findSceneObject } from "@/tools/xray-level-editor/lib/tools/scene-objects";

/**
 * Returns whether the scene's object outline contains an object.
 */
export function isSceneObjectListed(objects: Nullable<SceneObjectsOutline>, id: SceneObjectId): boolean {
  return objects !== null && findSceneObject(objects.tools, id) !== null;
}

/**
 * Finds the scene object of a viewport hit on a model or a helper.
 *
 * @returns The object, or null for a surface or an object missing from the outline.
 */
export function toLevelEditorPick(
  hit: Nullable<RenderLevelHit>,
  objects: Nullable<SceneObjectsOutline>
): Nullable<SceneObjectId> {
  const id: Nullable<SceneObjectId> =
    hit?.kind === ERenderLevelHit.SPAWN || hit?.kind === ERenderLevelHit.HELPER
      ? toSceneRenderObject(hit.object)
      : null;

  return id && isSceneObjectListed(objects, id) ? id : null;
}

/**
 * Returns the viewport selection that outlines an object's model.
 *
 * An object without a model gets no outline; the helper options lift its helper instead.
 */
export function toLevelEditorSelection(id: Nullable<SceneObjectId>): Nullable<RenderSelection> {
  const object: Nullable<number> = id ? toSceneRenderId(id) : null;

  return object === null ? null : toLevelSpawnSelection(object);
}
