import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { SaveAltIcon } from "@xrf/ui/icons/save-alt";
import { ReactElement, useCallback } from "react";

import { askToSave } from "@/core/path/native-dialog";
import {
  DEFAULT_MANIFEST_NAME,
  MANIFEST_FILTERS,
  withExternManifestExtension,
} from "@/tools/exports-explorer/lib/extern-manifest";
import { ExportsService } from "@/tools/exports-explorer/services/exports.service";

export interface IExportsSaveActionProps extends BaseComponentProps {
  isDisabled?: boolean;
}

/**
 * Button that saves the open project's externs as a manifest, in a format `xrf-cli externs export` writes.
 */
export function ExportsSaveAction({
  "data-testid": dataTestId = "exports-save-action",
  id,
  className,
  isDisabled = false,
}: IExportsSaveActionProps): ReactElement {
  const exportsService: ExportsService = useInjection(ExportsService);

  const onSave = useCallback(async (): Promise<void> => {
    const selected: Nullable<string> = await askToSave({
      title: "Save exports manifest",
      start: DEFAULT_MANIFEST_NAME,
      filters: MANIFEST_FILTERS,
    });

    if (!selected) {
      return;
    }

    // The extension chooses the format, and the save dialog returns whatever name was typed.
    await exportsService.exportManifest(withExternManifestExtension(selected));
  }, [exportsService]);

  return (
    <EditorIconAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={"Save exports"}
      description={"Save exports as a JSON, XML, or HTML manifest"}
      icon={<SaveAltIcon />}
      isDisabled={isDisabled}
      onClick={() => void onSave()}
    />
  );
}
