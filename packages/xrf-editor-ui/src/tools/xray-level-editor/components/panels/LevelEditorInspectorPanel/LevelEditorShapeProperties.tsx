import { formatCount } from "@xrf/format";
import { ESceneObjectProperties } from "@xrf/ipc/types/xrf-editor-levels";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { ReactElement } from "react";

import {
  describeSceneShape,
  describeSceneShapeUsage,
} from "@/tools/xray-level-editor/lib/inspector/scene-object-format";
import { TSceneObjectPropertiesOf } from "@/tools/xray-level-editor/lib/inspector/scene-object-kinds";

interface ILevelEditorShapePropertiesProps {
  properties: TSceneObjectPropertiesOf<ESceneObjectProperties.SHAPE>;
}

/**
 * Inspector section of a shape: its usage, spheres and boxes.
 */
export function LevelEditorShapeProperties({ properties }: ILevelEditorShapePropertiesProps): ReactElement {
  const { shape } = properties;

  return (
    <EditorPanelSection title={"Shape"} caption={describeSceneShapeUsage(shape.usage)}>
      <EditorPanelProperty
        label={`Elements (${formatCount(shape.elements.length)})`}
        value={describeSceneShape(shape)}
        isMonospace
      />
    </EditorPanelSection>
  );
}
