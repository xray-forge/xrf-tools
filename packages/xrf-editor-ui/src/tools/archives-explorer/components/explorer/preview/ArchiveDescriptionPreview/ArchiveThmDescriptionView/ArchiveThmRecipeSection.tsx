import { ArchiveThmParameters } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { formatColorWord, NOT_DECLARED } from "../ArchiveDescriptionPreview.utils";
import { ArchiveThmFlagList } from "./ArchiveThmFlagList";

interface IArchiveThmRecipeSectionProps extends BaseComponentProps {
  parameters: Nullable<ArchiveThmParameters>;
  fadeDelay: Nullable<number>;
}

/**
 * What the converter was told to do, and has already carried out.
 */
export function ArchiveThmRecipeSection({
  "data-testid": dataTestId = "archive-thm-recipe-section",
  id,
  className,
  parameters,
  fadeDelay,
}: IArchiveThmRecipeSectionProps): ReactElement {
  return (
    <EditorPanelSection
      data-testid={dataTestId}
      id={id}
      className={className}
      title={"Build recipe"}
      caption={"What the converter was told to do, which it has already carried out"}
    >
      {parameters ? (
        <>
          <EditorPanelProperty isInline label={"Format"} value={parameters.formatLabel} />

          <EditorPanelProperty isInline label={"Mip filter"} value={parameters.mipFilterLabel} />

          <EditorPanelProperty
            isInline
            label={"Converted size"}
            value={`${parameters.width} × ${parameters.height}`}
            isMonospace
          />

          <EditorPanelProperty
            isInline
            label={"Border colour"}
            value={formatColorWord(parameters.borderColor)}
            isMonospace
          />

          <EditorPanelProperty
            isInline
            label={"Fade colour"}
            value={formatColorWord(parameters.fadeColor)}
            isMonospace
          />

          <EditorPanelProperty isInline label={"Fade amount"} value={parameters.fadeAmount} />

          <EditorPanelProperty
            isInline
            label={"Fade delay"}
            value={fadeDelay === null ? NOT_DECLARED : fadeDelay}
            caption={"Mip level the converter starts fading from"}
          />

          <EditorPanelProperty isInline label={"Flags"} value={<ArchiveThmFlagList flags={parameters.flags} />} />

          {parameters.unnamedFlags ? (
            <EditorPanelProperty
              isInline
              label={"Unnamed bits"}
              value={formatColorWord(parameters.unnamedFlags)}
              caption={"Bits the flag word carries that the SDK has no name for"}
              isMonospace
            />
          ) : null}
        </>
      ) : (
        <EditorPanelProperty isInline label={"Parameters"} value={NOT_DECLARED} />
      )}
    </EditorPanelSection>
  );
}
