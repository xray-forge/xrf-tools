import { ReactElement, ReactNode } from "react";

import { EditorIconAction } from "#/editor/icon-action";
import { BaseComponentProps } from "#/element-types";

export interface IEditorViewToggleProps extends BaseComponentProps {
  /** Accessible name, the same whether the toggle is on or off. */
  label: string;
  /** Tooltip with the current state; defaults to the label. */
  description?: string;
  icon: ReactNode;
  isOn: boolean;
  /** Reason the toggle is unavailable, shown in the tooltip while disabled. */
  unavailableTitle?: string;
  isDisabled?: boolean;
  onToggle: () => void;
}

/**
 * On/off toggle of a view option in an editor toolbar.
 */
export function EditorViewToggle({
  "data-testid": dataTestId = "editor-view-toggle",
  id,
  className,
  label,
  description = label,
  icon,
  isOn,
  unavailableTitle,
  isDisabled = false,
  onToggle,
}: IEditorViewToggleProps): ReactElement {
  return (
    <EditorIconAction
      data-testid={dataTestId}
      aria-pressed={isOn}
      id={id}
      className={className}
      label={label}
      description={isDisabled && unavailableTitle ? unavailableTitle : description}
      icon={icon}
      isActive={isOn}
      isDisabled={isDisabled}
      onClick={onToggle}
    />
  );
}
