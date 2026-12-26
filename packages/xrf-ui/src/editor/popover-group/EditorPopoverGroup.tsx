import { ReactElement, ReactNode } from "react";

import { EditorPopoverAction } from "#/editor/popover-action";
import { EditorPopoverContent } from "#/editor/popover-content";
import { BaseComponentProps } from "#/element-types";

export interface IEditorPopoverGroupProps extends BaseComponentProps {
  /** Accessible name of the trigger and the popover, the same in every state. */
  label: string;
  /** Current state of the toggles, shown in the tooltip. */
  description: string;
  icon: ReactNode;
  /** Whether any of the toggles is on. */
  isActive: boolean;
  /** Resets every section, from a button in the popover's heading; omit it while nothing differs from the default. */
  onReset?: () => void;
  /** Tooltip of the reset button, naming the values it restores. */
  resetLabel?: string;
  /** Toggles, each an `EditorPopoverGroupSection`. */
  children: ReactNode;
}

/**
 * Trigger that opens a popover of related view toggles.
 */
export function EditorPopoverGroup({
  "data-testid": dataTestId = "editor-popover-group",
  id,
  className,
  label,
  description,
  icon,
  isActive,
  onReset,
  resetLabel,
  children,
}: IEditorPopoverGroupProps): ReactElement {
  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={description}
      icon={icon}
      isActive={isActive}
    >
      <EditorPopoverContent label={label} resetLabel={resetLabel} onReset={onReset}>
        {children}
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}
