import { useInjection } from "@wirestate/react";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback } from "react";

import { AssetRootFormRow } from "@/core/assets/components/AssetRootFormRow";
import { useAssetRootField } from "@/core/assets/lib/use-asset-root-field";
import { OGF_FILE_FILTERS } from "@/core/path/file-filters";
import { EToolId } from "@/core/routing/tool";
import { PickerForm } from "@/core/shell/chrome/PickerForm";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";
import { VisualsSequencerService } from "@/tools/xray-visuals-sequencer/services/visuals-sequencer";

interface IVisualsSequencerOpenFormProps extends BaseComponentProps {
  /** Called when an open attempt ends, whether it succeeded or failed. */
  onFinished?: () => void;
}

/**
 * Form that opens the model whose motions a track is built from.
 */
export function VisualsSequencerOpenForm({ onFinished }: IVisualsSequencerOpenFormProps): ReactElement {
  const sequencerService: VisualsSequencerService = useInjection(VisualsSequencerService);

  const log: Logger = useLogger(__MODULE_NAME__);

  const isLoading: boolean = sequencerService.visual.isLoading;

  const visual: IPathField = usePathField({
    tool: EToolId.XRAY_VISUALS_SEQUENCER,
    id: "visual",
    title: "Select ogf visual",
    filters: OGF_FILE_FILTERS,
    isDisabled: isLoading,
  });

  const assetRoot: IPathField = useAssetRootField(EToolId.XRAY_VISUALS_SEQUENCER, isLoading);

  const onOpen = useCallback(async () => {
    if (!visual.value) {
      log.info("Cannot open a visual without a path");

      return;
    }

    await sequencerService.openFile(visual.value, assetRoot.value);

    onFinished?.();
  }, [assetRoot.value, log, onFinished, sequencerService, visual.value]);

  return (
    <PickerForm
      isLoading={isLoading}
      title={"Open a visual to sequence"}
      description={"Reads the model and names every motion it can play. Nothing is written."}
      error={sequencerService.visual.error?.message}
      submitLabel={"Open"}
      isSubmitDisabled={!visual.isValid}
      onSubmit={onOpen}
    >
      <PathFormRow
        label={"Visual file"}
        description={"Ogf model whose motions the track is built from"}
        isDisabled={isLoading}
        field={visual}
      />

      <AssetRootFormRow field={assetRoot} isDisabled={isLoading} />
    </PickerForm>
  );
}
