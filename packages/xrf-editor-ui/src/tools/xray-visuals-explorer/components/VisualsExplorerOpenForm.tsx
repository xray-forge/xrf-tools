import { useInjection } from "@wirestate/react";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ChoiceFormRow } from "@xrf/ui/form/choice-row";
import { ReactElement, useCallback } from "react";

import { AssetRootFormRow } from "@/core/assets/components/AssetRootFormRow";
import { useAssetRootField } from "@/core/assets/lib/use-asset-root-field";
import { VISUAL_SOURCE_FILE_FILTERS } from "@/core/path/file-filters";
import { EToolId } from "@/core/routing/tool";
import { PickerForm } from "@/core/shell/chrome/PickerForm";
import { IPathField, PathFormRow, usePathField, useRememberedValue } from "@/core/ui/form";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";
import { VisualsBrowseService } from "@/tools/xray-visuals-explorer/services/visuals-browse";

import { EVisualOpenMode, OPEN_MODE_OPTIONS, OPEN_MODES } from "./VisualsExplorerOpenForm.utils";

interface IVisualsExplorerOpenFormProps extends BaseComponentProps {
  /**
   * Called when an open attempt ends, whether it succeeded or failed.
   */
  onFinished?: () => void;
}

/**
 * Form that opens a folder to browse or a single model.
 */
export function VisualsExplorerOpenForm({
  "data-testid": dataTestId = "visuals-explorer-open-form",
  id,
  className,
  onFinished,
}: IVisualsExplorerOpenFormProps): ReactElement {
  const visualsService: VisualsService = useInjection(VisualsService);
  const browseService: VisualsBrowseService = useInjection(VisualsBrowseService);

  const log: Logger = useLogger(__MODULE_NAME__);

  const isLoading: boolean =
    visualsService.visual.isLoading || browseService.roots.isLoading || browseService.visuals.isLoading;

  // The last mode is remembered, with browsing as the default.
  const [mode, setMode] = useRememberedValue<EVisualOpenMode>({
    allowed: OPEN_MODES,
    tool: EToolId.XRAY_VISUALS_EXPLORER,
    fallback: EVisualOpenMode.DIRECTORY,
    id: "mode",
  });

  const visual: IPathField = usePathField({
    tool: EToolId.XRAY_VISUALS_EXPLORER,
    id: "visual",
    title: "Select ogf visual or SDK object",
    filters: VISUAL_SOURCE_FILE_FILTERS,
    isDisabled: isLoading,
  });

  const root: IPathField = usePathField({
    tool: EToolId.XRAY_VISUALS_EXPLORER,
    id: "root",
    title: "Select gamedata or meshes directory",
    isDirectory: true,
    isDisabled: isLoading,
  });

  const assetRoot: IPathField = useAssetRootField(EToolId.XRAY_VISUALS_EXPLORER, isLoading);

  const field: IPathField = mode === EVisualOpenMode.DIRECTORY ? root : visual;

  const onOpen = useCallback(async () => {
    if (!field.value) {
      log.info("Cannot open a visual without a path");

      return;
    }

    // Each mode starts a new session, so the other mode's one is closed first. A model of the previous root would not
    // be in the new tree.
    if (mode === EVisualOpenMode.DIRECTORY) {
      await visualsService.close();

      // The form stays open and shows the error when the root fails to open.
      if (!(await browseService.open(field.value, assetRoot.value))) {
        return;
      }
    } else {
      await browseService.close();
      await visualsService.openFile(field.value, assetRoot.value);
    }

    onFinished?.();
  }, [assetRoot.value, browseService, field.value, log, mode, onFinished, visualsService]);

  return (
    <PickerForm
      data-testid={dataTestId}
      id={id}
      className={className}
      isLoading={isLoading}
      title={"Open game visuals"}
      description={
        mode === EVisualOpenMode.DIRECTORY
          ? "Lists every visual under the root, archives included. Nothing is written."
          : "Reads the model, or compiles an SDK object, and shows its bind pose. Nothing is written."
      }
      error={
        visualsService.visual.error?.message ??
        browseService.roots.error?.message ??
        browseService.visuals.error?.message
      }
      submitLabel={mode === EVisualOpenMode.DIRECTORY ? "Browse" : "Open"}
      isSubmitDisabled={!field.isValid}
      onSubmit={onOpen}
    >
      <ChoiceFormRow
        label={"Open"}
        description={"Browse a whole root, or one model on its own"}
        options={OPEN_MODE_OPTIONS}
        value={mode}
        isRequired={false}
        isDisabled={isLoading}
        onChange={setMode}
      />

      {mode === EVisualOpenMode.DIRECTORY ? (
        <PathFormRow
          label={"Meshes root"}
          description={"Gamedata directory to browse"}
          isDisabled={isLoading}
          field={root}
        />
      ) : (
        <PathFormRow
          label={"Visual file"}
          description={"Ogf model, or SDK .object to compile"}
          isDisabled={isLoading}
          field={visual}
        />
      )}

      <AssetRootFormRow field={assetRoot} isDisabled={isLoading} />
    </PickerForm>
  );
}
