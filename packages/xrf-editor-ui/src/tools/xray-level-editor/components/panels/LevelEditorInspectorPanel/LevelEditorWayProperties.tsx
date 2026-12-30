import { formatCount } from "@xrf/format";
import { ESceneObjectProperties, SceneWayPoint } from "@xrf/ipc/types/xrf-editor-levels";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { ReactElement } from "react";

import {
  describeSceneWayType,
  formatSceneList,
  formatScenePoint,
} from "@/tools/xray-level-editor/lib/inspector/scene-object-format";
import { TSceneObjectPropertiesOf } from "@/tools/xray-level-editor/lib/inspector/scene-object-kinds";

/**
 * Formats a way point's name, position and link count.
 */
function describeWayPoint(point: SceneWayPoint): string {
  return `${point.name} at ${formatScenePoint(point.position)}, ${formatCount(point.links.length)} links`;
}

interface ILevelEditorWayPropertiesProps {
  properties: TSceneObjectPropertiesOf<ESceneObjectProperties.WAY>;
}

/**
 * Inspector section of a way: its type, link count and points.
 */
export function LevelEditorWayProperties({ properties }: ILevelEditorWayPropertiesProps): ReactElement {
  const { points } = properties;
  const links: number = points.reduce((sum: number, point: SceneWayPoint) => sum + point.links.length, 0);

  return (
    <EditorPanelSection title={"Way"}>
      <EditorPanelProperty label={"Way type"} value={describeSceneWayType(properties.wayType)} />
      <EditorPanelProperty label={"Links"} value={formatCount(links)} />
      <EditorPanelProperty
        label={`Points (${formatCount(points.length)})`}
        value={formatSceneList(points, describeWayPoint)}
        isMonospace
      />
    </EditorPanelSection>
  );
}
