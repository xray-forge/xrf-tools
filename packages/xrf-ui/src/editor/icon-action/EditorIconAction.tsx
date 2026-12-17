import { AriaAttributes, DOMAttributes, MouseEventHandler, ReactElement, ReactNode } from "react";

import { IconButton } from "#/button";
import { StyledComponentProps } from "#/element-types";
import { Tooltip } from "#/overlay";
import { cn, CONTROL } from "#/theme";
import { svgIconClasses } from "#/theme/styles";
import { getControlStateSx, mergeSx } from "#/theme/sx";

interface IEditorIconActionProps
  extends
    StyledComponentProps,
    Pick<AriaAttributes, "aria-controls" | "aria-expanded" | "aria-haspopup" | "aria-pressed">,
    Pick<
      DOMAttributes<HTMLButtonElement>,
      "onBlur" | "onKeyDown" | "onKeyUp" | "onLostPointerCapture" | "onPointerDown"
    > {
  label: string;
  description: string;
  /** Heads the tooltip above the description, naming what the action is before what it stands at. */
  title?: string;
  icon: ReactNode;
  isDisabled?: boolean;
  /** The control is doing something: a toggle that is on, or a value that differs from its default. */
  isActive?: boolean;
  /** Left out by an action that lasts while it is held down. */
  onClick?: MouseEventHandler<HTMLButtonElement>;
  /** The secondary action, from a right click or the context menu key; the browser's own menu is the caller's. */
  onContextMenu?: MouseEventHandler<HTMLButtonElement>;
}

/**
 * Compact editor action with an accessible name and a tooltip that remains available while disabled, headed by its
 * title where it has one.
 */
export function EditorIconAction({
  "data-testid": dataTestId = "editor-icon-action",
  id,
  className,
  label,
  description,
  title,
  icon,
  isDisabled = false,
  isActive = false,
  onClick,
  onContextMenu,
  sx,
  ...rest
}: IEditorIconActionProps): ReactElement {
  return (
    <Tooltip
      describeChild
      title={
        title && title !== description ? (
          <span className={"flex flex-col gap-0.5"}>
            <span className={"font-semibold"}>{title}</span>
            <span className={"opacity-80"}>{description}</span>
          </span>
        ) : (
          description
        )
      }
    >
      <span className={"inline-flex"}>
        <IconButton
          {...rest}
          data-testid={dataTestId}
          aria-label={label}
          aria-description={description}
          id={id}
          className={cn("h-editor-action w-editor-action p-0", className)}
          disabled={isDisabled}
          size={"small"}
          sx={mergeSx(
            getControlStateSx(isActive),
            { [`& .${svgIconClasses.root}`]: { fontSize: CONTROL.editorActionIconSize } },
            sx
          )}
          onClick={onClick}
          onContextMenu={onContextMenu}
        >
          {icon}
        </IconButton>
      </span>
    </Tooltip>
  );
}
