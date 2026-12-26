import { formatSeconds } from "@xrf/format";
import { ArchiveDescribeScope, ArchivePpeDescription } from "@xrf/ipc/types/xrf-editor-archives";
import { EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { ArchiveDescriptionReference } from "../ArchiveDescriptionReference";
import { describeKeyedParameters } from "./ArchivePpeDescriptionView.utils";

interface IArchivePpeEffectSectionProps extends BaseComponentProps {
  description: ArchivePpeDescription;
  scope: ArchiveDescribeScope;
}

/**
 * Section with the totals of a post-process effect.
 */
export function ArchivePpeEffectSection({
  "data-testid": dataTestId = "archive-ppe-effect-section",
  id,
  className,
  description,
  scope,
}: IArchivePpeEffectSectionProps): ReactElement {
  const { colorMap } = description;

  return (
    <EditorPanelSection data-testid={dataTestId} id={id} className={className} title={"Effect"}>
      <EditorPanelProperty
        isInline
        label={"Runs for"}
        value={formatSeconds(description.lengthSeconds)}
        caption={"Its longest parameter decides it, not where its last key sits"}
      />

      <EditorPanelProperty
        isInline
        label={"Keys"}
        value={`${description.keys}`}
        caption={describeKeyedParameters(description)}
      />

      <EditorPanelProperty
        isInline
        label={"Version"}
        value={`${description.version}`}
        caption={description.version < 2 ? "Below version 2, which is where colour grading was added" : null}
      />

      {colorMap?.texture ? (
        <ArchiveDescriptionReference label={"Colour grading"} reference={colorMap.texture} scope={scope} />
      ) : null}

      {colorMap && !colorMap.isUsed ? (
        <EditorPanelProperty
          isInline
          label={"Colour grading"}
          value={"Not declared"}
          caption={"The effect carries the parameter but names no gradient, so it grades nothing"}
        />
      ) : null}
    </EditorPanelSection>
  );
}
