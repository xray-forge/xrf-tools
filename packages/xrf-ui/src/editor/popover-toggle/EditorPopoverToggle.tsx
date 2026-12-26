import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode, useCallback } from "react";

import { EditorPopoverAction } from "#/editor/popover-action";
import { EditorPopoverContent } from "#/editor/popover-content";
import { EditorPopoverGroupSection } from "#/editor/popover-group";
import { EditorPopoverNote } from "#/editor/popover-row";
import { BaseComponentProps } from "#/element-types";

export interface IEditorPopoverToggleProps extends BaseComponentProps {
  /** Accessible name, the same whether the toggle is on or off. */
  label: string;
  /** Current state of the settings, shown in the tooltip; while disabled, the reason. */
  description: string;
  icon: ReactNode;
  isOn: boolean;
  /** Name of the checkbox in the popover, which flips the toggle from the keyboard. */
  toggleLabel: string;
  /**
   * Whether the toggle cannot be flipped; a click then opens the popover, with `description` in place of the settings.
   */
  isDisabled?: boolean;
  /** Whether the popover takes the wider width, for rows of several named choices. */
  isWide?: boolean;
  /** Popover content above the toggle, shown whether it is on or off. */
  header?: ReactNode;
  /** Reason the settings have no effect now, shown in their place; the toggle still works. */
  lockedReason?: Nullable<string>;
  onToggle: () => void;
  /** Resets the settings, from a button in the toggle's heading; omit it while nothing differs from the default. */
  onReset?: () => void;
  /** Tooltip of the reset button, naming the values it restores. */
  resetLabel?: string;
  /** Settings under the toggle; a further section brings its own heading. */
  children: ReactNode;
}

/**
 * View toggle with settings behind it: a click flips it and a right click opens the settings.
 *
 * While disabled, a click opens the popover too.
 */
export function EditorPopoverToggle({
  "data-testid": dataTestId = "editor-popover-toggle",
  id,
  className,
  label,
  description,
  icon,
  isOn,
  toggleLabel,
  isDisabled = false,
  isWide = false,
  header = null,
  lockedReason = null,
  onToggle,
  onReset,
  resetLabel,
  children,
}: IEditorPopoverToggleProps): ReactElement {
  const reason: Nullable<string> = isDisabled ? description : lockedReason;

  const onClick = useCallback(() => onToggle(), [onToggle]);

  return (
    <EditorPopoverAction
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={isDisabled ? description : `${description}. Right-click for its settings`}
      icon={icon}
      isActive={isOn && !isDisabled}
      // A click on a disabled toggle opens the popover, so the corner mark says so.
      kind={isDisabled ? "popover" : "toggle"}
      onClick={isDisabled ? undefined : onClick}
    >
      <EditorPopoverContent label={label} isWide={isWide}>
        {header}

        <EditorPopoverGroupSection
          label={toggleLabel}
          isOn={isOn && !isDisabled}
          isDisabled={isDisabled}
          resetLabel={resetLabel}
          onToggle={onToggle}
          onReset={reason ? undefined : onReset}
        />

        {reason ? <EditorPopoverNote>{reason}</EditorPopoverNote> : children}
      </EditorPopoverContent>
    </EditorPopoverAction>
  );
}
