import { useInjection } from "@wirestate/react";
import { AsyncState } from "@xrf/async";
import { formatHex } from "@xrf/format";
import { SceneObjectDescription, SceneObjectId, SceneObjectOutline } from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";
import {
  EditorPanelEmpty,
  EditorPanelProperty,
  EditorPanelSection,
  EditorPanelSectionEmpty,
} from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import {
  formatScenePoint,
  formatSceneRotation,
  formatSceneScale,
} from "@/tools/xray-level-editor/lib/inspector/scene-object-format";
import { SCENE_TOOL_LABELS } from "@/tools/xray-level-editor/lib/tools/scene-tools";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/xray-level-editor/services/level-editor-selection";

import { LevelEditorObjectProperties } from "./LevelEditorObjectProperties";

/**
 * Describes a selected object without a description: being read, unreadable or gone from the scene.
 */
function describePendingRead(read: AsyncState<Nullable<SceneObjectDescription>>): string {
  if (read.isFailed) {
    return `The object could not be read: ${read.error?.message ?? "no reason given"}`;
  }

  return read.isReady ? "The scene no longer holds the object." : "Reading the object.";
}

/**
 * Inspector panel of the selected scene object.
 *
 * The name, tool and group come from the outline; the transform and the kind's properties appear once read.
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
  const read: AsyncState<Nullable<SceneObjectDescription>> = selectionService.description.state;
  const description: Nullable<SceneObjectDescription> = read.value;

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
          <EditorPanelSectionEmpty label={describePendingRead(read)} />
        )}
      </EditorPanelSection>

      {description ? <LevelEditorObjectProperties properties={description.properties} /> : null}
    </EditorPanel>
  );
}
