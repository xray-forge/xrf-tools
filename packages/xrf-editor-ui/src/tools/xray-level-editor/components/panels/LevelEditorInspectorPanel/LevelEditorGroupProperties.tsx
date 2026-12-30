import { formatCount } from "@xrf/format";
import { ESceneObjectProperties } from "@xrf/ipc/types/xrf-editor-levels";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { ReactElement } from "react";

import { TSceneObjectPropertiesOf } from "@/tools/xray-level-editor/lib/inspector/scene-object-kinds";

interface ILevelEditorGroupPropertiesProps {
  properties: TSceneObjectPropertiesOf<ESceneObjectProperties.GROUP>;
}

/**
 * Inspector section of a group: its object count.
 *
 * The Outliner lists each member under its own tool, with the group's name.
 */
export function LevelEditorGroupProperties({ properties }: ILevelEditorGroupPropertiesProps): ReactElement {
  return (
    <EditorPanelSection title={"Group"}>
      <EditorPanelProperty label={"Members"} value={formatCount(properties.members)} />
    </EditorPanelSection>
  );
}
