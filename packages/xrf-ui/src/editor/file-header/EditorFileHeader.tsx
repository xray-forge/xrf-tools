import { ReactElement, ReactNode } from "react";

import { EditorIconAction } from "#/editor/icon-action";
import { BaseComponentProps } from "#/element-types";
import { CloseIcon } from "#/icons/close";
import { DescriptionOutlinedIcon } from "#/icons/description-outlined";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditorFileHeaderProps extends BaseComponentProps {
  /** Full engine path or name of the open subject. */
  name: string;
  /** Short note beside the name, such as a size or a count. */
  caption?: ReactNode;
  /** Icon of the subject's kind; a file by default. */
  icon?: ReactNode;
  /** Actions on the subject, drawn before the close action. */
  actions?: ReactNode;
  /** Name of the close action, for a subject that is not a file. */
  closeLabel?: string;
  closeDescription?: string;
  /** Clears the selection; omit it when there is nothing to return to. */
  onClose?: () => void;
}

/**
 * Header naming the open subject above its view, with its actions and a close button.
 */
export function EditorFileHeader({
  "data-testid": dataTestId = "editor-file-header",
  id,
  className,
  name,
  caption,
  icon = <DescriptionOutlinedIcon className={"text-text-secondary"} fontSize={"small"} />,
  actions,
  closeLabel = "Close file",
  closeDescription = "Clear the selection and close this file",
  onClose,
}: IEditorFileHeaderProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("flex min-h-header items-center gap-2 border-b border-divider header-band px-3", className)}
    >
      {icon}

      <Typography className={"min-w-0 grow font-monospace"} noWrap variant={"body2"} title={name}>
        {name}
      </Typography>

      {caption ? (
        <Typography className={"text-text-secondary"} noWrap variant={"caption"}>
          {caption}
        </Typography>
      ) : null}

      {actions}

      {onClose ? (
        <EditorIconAction
          data-testid={`${dataTestId}-close`}
          label={closeLabel}
          description={closeDescription}
          icon={<CloseIcon />}
          onClick={onClose}
        />
      ) : null}
    </div>
  );
}
