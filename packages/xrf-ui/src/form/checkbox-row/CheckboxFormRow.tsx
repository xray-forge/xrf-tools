import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { Checkbox } from "#/form/control";
import { FormRow } from "#/form/row";

export interface ICheckboxFormRowProps extends BaseComponentProps {
  label: string;
  description?: string;
  isChecked: boolean;
  /** Whether to show neither checked nor clear, as for a group with only some items on. */
  isIndeterminate?: boolean;
  isDisabled?: boolean;
  onChange: (isChecked: boolean) => void;
}

/**
 * Controlled checkbox row, with its label and description linked to the input.
 */
export function CheckboxFormRow({
  "data-testid": dataTestId = "checkbox-form-row",
  id,
  className,
  label,
  description,
  isChecked,
  isIndeterminate = false,
  isDisabled = false,
  onChange,
}: ICheckboxFormRowProps): ReactElement {
  return (
    <FormRow label={label} description={description} controlId={id} isInline>
      {({ id: controlId, "aria-labelledby": labelId, "aria-describedby": describedBy }) => (
        <Checkbox
          data-testid={dataTestId}
          id={controlId}
          className={className}
          slotProps={{ input: { "aria-labelledby": labelId, "aria-describedby": describedBy } }}
          size={"small"}
          checked={isChecked}
          indeterminate={isIndeterminate}
          disabled={isDisabled}
          onChange={(_, checked) => onChange(checked)}
        />
      )}
    </FormRow>
  );
}
