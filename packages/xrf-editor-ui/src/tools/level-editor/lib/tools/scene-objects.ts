import { SceneObjectId, SceneObjectOutline, SceneObjectToolOutline } from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";

/**
 * A scene object as the outline lists it, or null where the outline lacks it.
 */
export function findSceneObject(
  tools: ReadonlyArray<SceneObjectToolOutline>,
  id: SceneObjectId
): Nullable<SceneObjectOutline> {
  return (
    tools
      .find((tool: SceneObjectToolOutline) => tool.tool === id.tool)
      ?.objects.find((it: SceneObjectOutline) => it.index === id.index) ?? null
  );
}
