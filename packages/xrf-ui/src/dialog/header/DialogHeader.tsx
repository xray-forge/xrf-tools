import { ReactElement, ReactNode } from "react";

import { IconButton } from "#/button";
import { DialogTitle } from "#/dialog/modal";
import { BaseComponentProps } from "#/element-types";
import { CloseIcon } from "#/icons/close";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";
import { Typography } from "#/typography";

export interface IDialogHeaderProps extends BaseComponentProps {
  title: string;
  /** Id of the heading text, for the dialog's `aria-labelledby`. */
  titleId: string;
  icon?: ReactNode;
  closeLabel?: string;
  /** Omit when the dialog's actions already dismiss it. */
  onClose?: () => void;
}

/**
 * Dialog heading with an optional decorative icon and a named close action.
 */
export function DialogHeader({
  "data-testid": dataTestId = "dialog-header",
  id,
  className,
  title,
  titleId,
  icon,
  closeLabel = "Close dialog",
  onClose,
}: IDialogHeaderProps): ReactElement {
  return (
    <DialogTitle
      data-testid={dataTestId}
      id={id}
      className={cn("flex items-center gap-2", className)}
      component={"div"}
    >
      {icon ? (
        <span aria-hidden={true} className={"inline-flex"}>
          {icon}
        </span>
      ) : null}

      <Typography id={titleId} className={"min-w-0 grow wrap-anywhere"} component={"h2"} variant={"h6"}>
        {title}
      </Typography>

      {onClose ? (
        <Tooltip title={closeLabel}>
          <IconButton aria-label={closeLabel} size={"small"} onClick={onClose}>
            <CloseIcon fontSize={"small"} />
          </IconButton>
        </Tooltip>
      ) : null}
    </DialogTitle>
  );
}
