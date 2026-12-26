import { ArchiveThmTextureType } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

interface IArchiveThmEngineSectionProps extends BaseComponentProps {
  textureType: ArchiveThmTextureType;
}

/**
 * Section with the texture type, which `LoadTHM` reads first, and a note when the engine reads nothing after it.
 *
 * That is the case for a bump map or a cube map, which are 743 of vanilla's 2,736 descriptors.
 */
export function ArchiveThmEngineSection({
  "data-testid": dataTestId = "archive-thm-engine-section",
  id,
  className,
  textureType,
}: IArchiveThmEngineSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Engine"}>
      <EditorPanelProperty
        isInline
        label={"Texture type"}
        value={textureType.label}
        caption={textureType.isDeclared ? null : "Not declared; the engine reads the zeroed default"}
      />

      {textureType.isReadByEngine ? null : (
        <Typography className={"py-panel-property text-text-secondary"} variant={"body2"}>
          {`LoadTHM takes nothing further from a ${textureType.label.toLowerCase()} descriptor: the bump, detail and material below are read by the converter and never by the engine.`}
        </Typography>
      )}
    </EditorPanelSection>
  );
}
