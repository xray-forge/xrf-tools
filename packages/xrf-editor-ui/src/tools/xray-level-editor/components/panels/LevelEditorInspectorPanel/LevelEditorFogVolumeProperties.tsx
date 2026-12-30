import { formatCount } from "@xrf/format";
import { ESceneObjectProperties } from "@xrf/ipc/types/xrf-editor-levels";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { ReactElement } from "react";

import { describeSceneShape } from "@/tools/xray-level-editor/lib/inspector/scene-object-format";
import { TSceneObjectPropertiesOf } from "@/tools/xray-level-editor/lib/inspector/scene-object-kinds";

interface ILevelEditorFogVolumePropertiesProps {
  properties: TSceneObjectPropertiesOf<ESceneObjectProperties.FOG_VOLUME>;
}

/**
 * Inspector section of a fog volume: its profile, export group and shape.
 */
export function LevelEditorFogVolumeProperties({ properties }: ILevelEditorFogVolumePropertiesProps): ReactElement {
  return (
    <EditorPanelSection title={"Fog volume"}>
      <EditorPanelProperty label={"Profile"} value={properties.profile ?? "None, an occlusion volume"} isMonospace />
      <EditorPanelProperty label={"Export group"} value={properties.group ?? "None"} />
      <EditorPanelProperty
        label={`Shape (${formatCount(properties.shape.elements.length)})`}
        value={describeSceneShape(properties.shape)}
        isMonospace
      />
    </EditorPanelSection>
  );
}
