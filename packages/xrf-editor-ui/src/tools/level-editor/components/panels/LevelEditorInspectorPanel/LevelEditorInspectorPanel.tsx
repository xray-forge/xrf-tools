import { useInjection } from "@wirestate/react";
import { formatHex } from "@xrf/format";
import { SceneObjectDescription, SceneObjectId, SceneObjectOutline } from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";
import { EditorPanelEmpty, EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import {
  formatScenePoint,
  formatSceneRotation,
  formatSceneScale,
} from "@/tools/level-editor/lib/inspector/scene-object-format";
import { SCENE_TOOL_LABELS } from "@/tools/level-editor/lib/tools/scene-tools";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/level-editor/services/level-editor-selection";

import { LevelEditorObjectProperties } from "./LevelEditorObjectProperties";

/**
 * What the selected scene object is: its name, tool and group from the outline, then where it stands and what its kind
 * keeps once its description is read.
 */
export function LevelEditorInspectorPanel({
  "data-testid": dataTestId = "level-editor-inspector-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const sceneService: LevelEditorSceneService = useInjection(LevelEditorSceneService);
  const selectionService: LevelEditorSelectionService = useInjection(LevelEditorSelectionService);

  const object: Nullable<SceneObjectOutline> = selectionService.selected;
  const objectId: Nullable<SceneObjectId> = selectionService.selectedId;
  const description: Nullable<SceneObjectDescription> = selectionService.selectedDescription;

  if (!object || !objectId) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Inspector"}>
        <EditorPanelEmpty
          label={
            sceneService.scene.value
              ? "Nothing selected. Pick an object in the Outliner."
              : "No scene open. Open one to inspect its objects."
          }
        />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Inspector"}>
      <EditorPanelSection title={object.name} caption={SCENE_TOOL_LABELS[objectId.tool]}>
        {object.group ? <EditorPanelProperty label={"Group"} value={object.group} /> : null}
        {description ? (
          <>
            <EditorPanelProperty label={"Position"} value={formatScenePoint(description.transform.position)} />
            <EditorPanelProperty label={"Rotation"} value={formatSceneRotation(description.transform.rotation)} />
            <EditorPanelProperty label={"Scale"} value={formatSceneScale(description.transform.scale)} />
            <EditorPanelProperty label={"Flags"} value={formatHex(description.flags)} isMonospace />
          </>
        ) : (
          <EditorPanelProperty label={"Properties"} value={selectionService.description.error?.message ?? "Reading"} />
        )}
      </EditorPanelSection>

      {description ? <LevelEditorObjectProperties properties={description.properties} /> : null}
    </EditorPanel>
  );
}
