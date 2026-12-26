import { formatCount } from "@xrf/format";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ILevelTextureReport } from "@/core/level/lib/texture/level-texture-report";

interface ILevelRendererTexturesSectionProps extends BaseComponentProps {
  textures: ILevelTextureReport;
}

/**
 * Counts of the level's textures: uploaded, not resident until a mode reads them, and unusable.
 */
export function LevelRendererTexturesSection({
  "data-testid": dataTestId = "level-renderer-textures-section",
  id,
  className,
  textures,
}: ILevelRendererTexturesSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Textures"}>
      <EditorPanelProperty label={"Uploaded"} value={formatCount(textures.uploaded)} />
      <EditorPanelProperty label={"Not resident"} value={formatCount(textures.notResident)} />
      <EditorPanelProperty label={"Unusable"} value={formatCount(textures.findings.length)} />
    </EditorPanelSection>
  );
}
