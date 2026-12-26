import { ArchivePackConfig } from "@xrf/ipc/types/xrf-archive-pack";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { FormRow } from "@xrf/ui/form/row";
import { StringListFormRow } from "@xrf/ui/form/string-list-row";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement } from "react";

import { PackerDirectoryList } from "@/tools/archives-packer/components/controls/PackerDirectoryList";
import { isWholeDirectory } from "@/tools/archives-packer/lib/pack-config";

interface IPackerSelectionSectionProps extends BaseComponentProps {
  config: ArchivePackConfig;
  isDisabled?: boolean;
  onChange: (patch: Partial<ArchivePackConfig>) => void;
}

/**
 * Section for the files that go into the archive, by the rules an xrCompress configuration has.
 */
export function PackerSelectionSection({
  "data-testid": dataTestId = "packer-selection-section",
  id,
  className,
  config,
  isDisabled,
  onChange,
}: IPackerSelectionSectionProps): ReactElement {
  return (
    <Stack data-testid={dataTestId} id={id} className={className} spacing={2}>
      {isWholeDirectory(config) ? (
        <Alert severity={"info"}>
          Nothing is selected, so the whole source directory is packed. Add a directory or a file to narrow it.
        </Alert>
      ) : null}

      <FormRow
        label={"Included directories"}
        description={"Directories to pack, relative to the source. Recursive directories take their children too"}
      >
        <PackerDirectoryList
          directories={config.includeDirectories}
          isDisabled={isDisabled}
          addLabel={"Add directory"}
          emptyLabel={"No directories listed."}
          recursiveLabel={"Recursive"}
          onChange={(includeDirectories) => onChange({ includeDirectories })}
        />
      </FormRow>

      <StringListFormRow
        label={"Included files"}
        description={"Individual files to pack, named relative to the source"}
        values={config.includeFiles}
        isDisabled={isDisabled}
        addLabel={"Add file"}
        emptyLabel={"No files listed."}
        placeholder={"shaders.xr"}
        onChange={(includeFiles) => onChange({ includeFiles })}
      />

      <FormRow
        label={"Excluded directories"}
        description={
          "Directories to leave out. A prefix match drops everything beneath it, otherwise only the exact path"
        }
      >
        <PackerDirectoryList
          directories={config.excludeDirectories}
          isDisabled={isDisabled}
          addLabel={"Add exclusion"}
          emptyLabel={"No exclusions."}
          recursiveLabel={"Prefix"}
          onChange={(excludeDirectories) => onChange({ excludeDirectories })}
        />
      </FormRow>

      <StringListFormRow
        label={"Excluded extensions"}
        description={"Patterns matched against a file extension, such as *.txt"}
        values={config.excludeExtensions}
        isDisabled={isDisabled}
        addLabel={"Add pattern"}
        emptyLabel={"No patterns."}
        placeholder={"*.txt"}
        onChange={(excludeExtensions) => onChange({ excludeExtensions })}
      />
    </Stack>
  );
}
