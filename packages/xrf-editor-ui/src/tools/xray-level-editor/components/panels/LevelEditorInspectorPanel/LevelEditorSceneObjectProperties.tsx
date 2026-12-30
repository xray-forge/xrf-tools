import { formatHex } from "@xrf/format";
import { ESceneObjectProperties } from "@xrf/ipc/types/xrf-editor-levels";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { ReactElement } from "react";

import { TSceneObjectPropertiesOf } from "@/tools/xray-level-editor/lib/inspector/scene-object-kinds";

interface ILevelEditorSceneObjectPropertiesProps {
  properties: TSceneObjectPropertiesOf<ESceneObjectProperties.SCENE_OBJECT>;
}

/**
 * Inspector section of a scene object: its library object and whether the objects roots contain it.
 */
export function LevelEditorSceneObjectProperties({ properties }: ILevelEditorSceneObjectPropertiesProps): ReactElement {
  return (
    <EditorPanelSection title={"Library object"}>
      <EditorPanelProperty label={"Reference"} value={properties.reference} isMonospace />
      <EditorPanelProperty
        label={"Object file"}
        value={properties.isFound ? "Found in the objects roots" : "Not found in the objects roots"}
      />
      <EditorPanelProperty label={"Object flags"} value={formatHex(properties.flags)} isMonospace />
    </EditorPanelSection>
  );
}
