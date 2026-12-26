import { useInjection } from "@wirestate/react";
import { EquipmentSheetDraftMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { ICON_CELL_SIZE_FIELD, INVENTORY_SECTION } from "@xrf/ipc/types/xrf-item";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverChoiceRow, EditorPopoverNote } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback, useMemo } from "react";

import { JobProgressView } from "@/core/jobs/components/JobProgressView";
import { IJobState } from "@/core/jobs/lib";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Sheet shown in the viewport.
 */
enum EShownSheet {
  OPEN = "open",
  NEW = "new",
}

const SHOWN_SHEET_OPTIONS: ReadonlyArray<IChoiceFormRowOption<EShownSheet>> = [
  { label: "Open", value: EShownSheet.OPEN },
  { label: "New", value: EShownSheet.NEW },
];

/**
 * Controls that make a new sheet and choose which of the two sheets is shown.
 */
export function EquipmentDraftControls({
  "data-testid": dataTestId = "equipment-draft-controls",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const editorService: SpriteEquipmentEditorService = useInjection(SpriteEquipmentEditorService);
  const draftService: EquipmentDraftService = useInjection(EquipmentDraftService);
  const viewService: EquipmentSheetViewService = useInjection(EquipmentSheetViewService);

  const { compose, densities, density } = draftService;
  const { cellSize } = editorService;
  const draft: Nullable<EquipmentSheetDraftMetadata> = draftService.draft;
  const job: Nullable<IJobState> = compose.job;

  const densityOptions: Array<IChoiceFormRowOption<string>> = useMemo(
    () => densities.map((it: number) => ({ label: String(it), value: String(it) })),
    [densities]
  );

  const onMake = useCallback(() => void draftService.make(), [draftService]);
  const onShownChange = useCallback(
    (shown: EShownSheet) => viewService.setDraftChosen(shown === EShownSheet.NEW),
    [viewService]
  );

  return (
    <div data-testid={dataTestId} id={id} className={cn("border-b border-divider surface-frame", className)}>
      <EditorPanelSection title={"From models"} caption={draft ? undefined : "Nothing is written until it is saved"}>
        <EditorPopoverChoiceRow
          label={"Density"}
          description={`Pixels a cell of the new sheet has on each side; the open one has ${cellSize}`}
          options={densityOptions}
          value={String(density)}
          isDisabled={compose.isRunning}
          onReset={density === cellSize ? undefined : () => draftService.setDensity(cellSize)}
          resetLabel={`Reset to the open sheet's: ${cellSize}`}
          onChange={(chosen: string) => draftService.setDensity(Number(chosen))}
        />

        {draft ? (
          <EditorPopoverChoiceRow
            label={"Show"}
            description={"Which of the two sheets is on screen"}
            options={SHOWN_SHEET_OPTIONS}
            value={viewService.isDraftChosen ? EShownSheet.NEW : EShownSheet.OPEN}
            onChange={onShownChange}
          />
        ) : null}

        {job ? (
          <JobProgressView className={"mt-2"} job={job} onCancel={compose.cancel} />
        ) : (
          <Button
            data-testid={"equipment-draft-make"}
            className={"mt-2"}
            size={"small"}
            variant={draft ? "outlined" : "contained"}
            disabled={draftService.isBusy || editorService.spriteImage.isLoading}
            onClick={onMake}
          >
            {draft ? "Make again" : "Make new sheet"}
          </Button>
        )}

        {compose.error ? (
          <Alert className={"mt-2"} severity={"error"}>
            {compose.error}
          </Alert>
        ) : null}

        {draft && draft.density !== draft.cellSize ? (
          <EditorPopoverNote className={"mt-2"}>
            {`Its cells are ${draft.density} pixels while the configs say ${draft.cellSize}: set ` +
              `${ICON_CELL_SIZE_FIELD} = ${draft.density} in [${INVENTORY_SECTION}] once it is in use.`}
          </EditorPopoverNote>
        ) : null}
      </EditorPanelSection>
    </div>
  );
}
