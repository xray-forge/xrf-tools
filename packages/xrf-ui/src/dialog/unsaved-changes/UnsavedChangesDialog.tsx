import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode, useId } from "react";

import { Button } from "#/button";
import { DialogHeader } from "#/dialog/header";
import { Dialog, DialogActions, DialogContent, DialogContentText } from "#/dialog/modal";
import { CircularProgress } from "#/feedback";

export interface IUnsavedChangesDialogProps {
  isOpen: boolean;
  /** Whether a save started here is still running, which disables every button. */
  isSaving?: boolean;
  title?: string;
  /** Work that would be lost, named by what holds it. */
  description: ReactNode;
  /** Saves the pending work and then leaves; null hides the save button. */
  onSave: Nullable<() => void>;
  onDiscard: () => void;
  onClose: () => void;
}

/**
 * Dialog shown when leaving would lose unsaved work.
 */
export function UnsavedChangesDialog({
  isOpen,
  isSaving = false,
  title = "Leave without saving?",
  description,
  onSave,
  onDiscard,
  onClose,
}: IUnsavedChangesDialogProps): ReactElement {
  const titleId: string = useId();
  const descriptionId: string = useId();

  return (
    <Dialog
      aria-labelledby={titleId}
      aria-describedby={descriptionId}
      open={isOpen}
      maxWidth={"xs"}
      fullWidth={true}
      onClose={isSaving ? undefined : onClose}
    >
      <DialogHeader title={title} titleId={titleId} />

      <DialogContent>
        <DialogContentText id={descriptionId} component={"div"} variant={"body2"}>
          {description}
        </DialogContentText>
      </DialogContent>

      <DialogActions>
        <Button autoFocus={true} size={"small"} disabled={isSaving} onClick={onClose}>
          Stay
        </Button>

        <Button size={"small"} color={"error"} disabled={isSaving} onClick={onDiscard}>
          Discard and leave
        </Button>

        {onSave ? (
          <Button
            size={"small"}
            variant={"contained"}
            disabled={isSaving}
            startIcon={isSaving ? <CircularProgress size={14} color={"inherit"} /> : null}
            onClick={onSave}
          >
            {isSaving ? "Saving" : "Save and leave"}
          </Button>
        ) : null}
      </DialogActions>
    </Dialog>
  );
}
