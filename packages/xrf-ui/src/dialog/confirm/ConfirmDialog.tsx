import { ReactElement, ReactNode, useId } from "react";

import { Button } from "#/button";
import { DialogHeader } from "#/dialog/header";
import { Dialog, DialogActions, DialogContent, DialogContentText } from "#/dialog/modal";
import { Breakpoint } from "#/theme/styles";

export interface IConfirmDialogProps {
  isOpen: boolean;
  /** Whether the command overwrites or deletes, which colours the confirming button red. */
  isDestructive?: boolean;
  /** Whether confirming is blocked, as while the description still needs an answer. */
  isConfirmDisabled?: boolean;
  title: string;
  /** Effect of the command on what it touches, rather than the command's name. */
  description: ReactNode;
  confirmLabel?: string;
  cancelLabel?: string;
  /** Maximum width, `xs` by default; widen it for a description longer than a sentence. */
  maxWidth?: Breakpoint;
  onConfirm: () => void;
  onClose: () => void;
}

/**
 * Confirmation dialog for a command that cannot be undone.
 *
 * Cancel has the initial focus, so a stray return key is safe.
 */
export function ConfirmDialog({
  isOpen,
  isConfirmDisabled,
  isDestructive,
  title,
  description,
  confirmLabel = "Confirm",
  cancelLabel = "Cancel",
  maxWidth = "xs",
  onConfirm,
  onClose,
}: IConfirmDialogProps): ReactElement {
  const titleId: string = useId();
  const descriptionId: string = useId();

  return (
    <Dialog
      aria-labelledby={titleId}
      aria-describedby={descriptionId}
      open={isOpen}
      maxWidth={maxWidth}
      fullWidth={true}
      onClose={onClose}
    >
      <DialogHeader title={title} titleId={titleId} />

      <DialogContent>
        <DialogContentText id={descriptionId} component={"div"} variant={"body2"}>
          {description}
        </DialogContentText>
      </DialogContent>

      <DialogActions>
        <Button autoFocus={true} size={"small"} onClick={onClose}>
          {cancelLabel}
        </Button>

        <Button
          size={"small"}
          variant={"contained"}
          color={isDestructive ? "error" : "primary"}
          disabled={isConfirmDisabled}
          onClick={onConfirm}
        >
          {confirmLabel}
        </Button>
      </DialogActions>
    </Dialog>
  );
}
