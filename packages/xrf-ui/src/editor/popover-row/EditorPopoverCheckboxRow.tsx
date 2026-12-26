import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { Checkbox } from "#/form/control";

import { EditorPopoverRow, IEditorPopoverRowControlProps } from "./EditorPopoverRow";

export interface IEditorPopoverCheckboxRowProps extends BaseComponentProps {
  label: string;
  /** Effect of the setting, shown in the label's tooltip. */
  description?: string;
  isChecked: boolean;
  isDisabled?: boolean;
  onChange: (isChecked: boolean) => void;
}

/**
 * Row of a toolbar popover with an on/off setting, its checkbox in the column of the other rows' controls.
 */
export function EditorPopoverCheckboxRow({
  "data-testid": dataTestId = "editor-popover-checkbox-row",
  id,
  className,
  label,
  description,
  isChecked,
  isDisabled = false,
  onChange,
}: IEditorPopoverCheckboxRowProps): ReactElement {
  return (
    <EditorPopoverRow
      id={id}
      className={className}
      label={label}
      description={description}
      isDisabled={isDisabled}
      isInline
    >
      {({ id: controlId, ...names }: IEditorPopoverRowControlProps) => (
        <Checkbox
          data-testid={dataTestId}
          id={controlId}
          // Cancels the checkbox's padding, so it lines up with a slider's rail.
          className={"-ml-1 p-0.5"}
          size={"small"}
          checked={isChecked}
          disabled={isDisabled}
          slotProps={{ input: names }}
          onChange={(_, checked: boolean) => onChange(checked)}
        />
      )}
    </EditorPopoverRow>
  );
}
