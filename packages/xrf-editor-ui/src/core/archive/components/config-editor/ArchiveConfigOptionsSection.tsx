import { BaseComponentProps } from "@xrf/ui/element-types";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement, ReactNode } from "react";

import { ArchiveVolumeOptionsFields } from "@/core/archive/components/ArchiveVolumeOptionsFields";
import { IArchiveConfigEditor, IArchiveEditedConfig } from "@/core/archive/services/archive-config-editor.service";

interface IArchiveConfigOptionsSectionProps extends BaseComponentProps {
  editor: IArchiveConfigEditor;
  /** Open configuration. */
  config: IArchiveEditedConfig;
  /** Prefix of the control ids. */
  fieldId: string;
  isDisabled?: boolean;
  /** Options of the tool itself, below the shared volume options. */
  children?: ReactNode;
}

/**
 * Section for how the volumes are written. The volume size belongs to the run, not to the configuration.
 */
export function ArchiveConfigOptionsSection({
  "data-testid": dataTestId = "archive-config-options-section",
  id,
  className,
  editor,
  config,
  fieldId,
  isDisabled,
  children,
}: IArchiveConfigOptionsSectionProps): ReactElement {
  return (
    <Stack data-testid={dataTestId} id={id} className={className} spacing={2}>
      <ArchiveVolumeOptionsFields
        id={fieldId}
        config={config}
        maxVolumeSizeMegabytes={editor.maxVolumeSizeMegabytes}
        defaultVolumeSizeMegabytes={editor.defaultVolumeSizeMegabytes}
        volumeSize={editor.volumeSize}
        volumeSizeError={editor.volumeSizeError}
        isDisabled={isDisabled}
        onVolumeSizeChange={editor.setVolumeSize}
        onChange={editor.patchConfig}
      />

      {children}
    </Stack>
  );
}
