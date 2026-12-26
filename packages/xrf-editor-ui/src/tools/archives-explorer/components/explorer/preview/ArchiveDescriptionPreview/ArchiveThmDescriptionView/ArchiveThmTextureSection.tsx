import { ArchiveDescribeScope, ArchiveThmTexture } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ArchiveDescriptionReference } from "../ArchiveDescriptionReference";
import { describeTextureShape } from "./ArchiveThmDescriptionView.utils";

interface IArchiveThmTextureSectionProps extends BaseComponentProps {
  texture: ArchiveThmTexture;
  scope: ArchiveDescribeScope;
}

/**
 * Section with the texture beside the descriptor, which no field of the file names.
 *
 * The declared size shows only when it differs from the texture. For a cube map it is the source strip of six faces,
 * which explains 53 of the 54 vanilla descriptors that differ.
 */
export function ArchiveThmTextureSection({
  "data-testid": dataTestId = "archive-thm-texture-section",
  id,
  className,
  texture,
  scope,
}: IArchiveThmTextureSectionProps): ReactElement {
  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Texture"}>
      <ArchiveDescriptionReference label={"File"} reference={texture.reference} scope={scope} />

      <EditorPanelProperty isInline label={"Size"} value={describeTextureShape(texture)} />

      {texture.declared ? (
        <EditorPanelProperty
          isInline
          label={"Declared size"}
          value={`${texture.declared.width} × ${texture.declared.height}`}
          caption={
            texture.declared.isCubeStrip
              ? "The six cube faces the descriptor was converted from, laid out in a row"
              : "What the descriptor records; the file beside it is the authority"
          }
        />
      ) : null}
    </EditorPanelSection>
  );
}
