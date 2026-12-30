import { SceneObjectId, SceneObjectOutline, SceneObjectToolOutline } from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";

/**
 * Finds a scene object in the outline by its tool and index, or null when the outline lacks it.
 */
export function findSceneObject(
  tools: ReadonlyArray<SceneObjectToolOutline>,
  id: SceneObjectId
): Nullable<SceneObjectOutline> {
  return tools.find((tool: SceneObjectToolOutline) => tool.tool === id.tool)?.objects[id.index] ?? null;
}
