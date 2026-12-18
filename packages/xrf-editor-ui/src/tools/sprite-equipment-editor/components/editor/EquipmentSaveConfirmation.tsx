import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { Nullable } from "@xrf/types";
import { ConfirmDialog } from "@xrf/ui/dialog/confirm";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback } from "react";

import {
  EquipmentSaveService,
  IEquipmentSaveConfirmation,
} from "@/tools/sprite-equipment-editor/services/equipment-save";

/**
 * Asks before a save writes over the sheet file, naming the file, what its pictures become and what an undo after it
 * can bring back. Cancelling writes nothing, and every change stays unsaved.
 */
export function EquipmentSaveConfirmation({
  "data-testid": dataTestId = "equipment-save-confirmation",
}: BaseComponentProps): ReactElement {
  const saveService: EquipmentSaveService = useInjection(EquipmentSaveService);
  const question: Nullable<IEquipmentSaveConfirmation> = saveService.confirmation;

  const onConfirm = useCallback(() => saveService.answer(true), [saveService]);

  const onClose = useCallback(() => saveService.answer(false), [saveService]);

  return (
    <ConfirmDialog
      data-testid={dataTestId}
      isOpen={question !== null}
      isDestructive={true}
      title={"Write over the sheet?"}
      confirmLabel={"Save"}
      description={question ? <EquipmentSaveConfirmationText question={question} /> : null}
      onConfirm={onConfirm}
      onClose={onClose}
    />
  );
}

function EquipmentSaveConfirmationText({ question }: { question: IEquipmentSaveConfirmation }): ReactElement {
  const { cellSize, file, made, moved, pasted, size } = question;
  const slots: string = `${formatCount(moved)} ${moved === 1 ? "slot moves" : "slots move"}`;
  const pastes: string = `${formatCount(pasted)} ${pasted === 1 ? "picture is" : "pictures are"} pasted over slots`;
  const pictures: string = made
    ? `Its pictures come from the new sheet${moved ? `, and ${slots} with them` : ""}.`
    : `Its pictures stay${moved ? `; ${slots} with them` : ""}.`;
  const sentences: ReadonlyArray<Nullable<string>> = [
    pictures,
    made && made.density !== cellSize
      ? `The new sheet has ${made.density} pixels a cell where the configs say ${cellSize}.`
      : null,
    pasted ? `${pastes} in place of what they showed, which an undo after saving does not bring back.` : null,
    size ? `It becomes ${size.columns} x ${size.rows} cells, and what the cells it loses show is not kept.` : null,
    made || moved ? "The configs of the items are written too." : null,
    made
      ? "The pictures the file holds now are not kept: an undo after saving puts the slots and configs back, not them."
      : moved
        ? "An undo after saving moves the slots and their pictures back; what the file shows under their new places is not kept."
        : null,
  ];

  return (
    <>
      Saving writes over
      <Typography className={"monospace py-1"} component={"div"} variant={"caption"}>
        {file}
      </Typography>
      {sentences.filter(Boolean).join(" ")}
    </>
  );
}
