import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { useCommitOnSubmit } from "@xrf/ui/form/commit";
import { FilePickerInput } from "@xrf/ui/form/file-picker";
import { FormRow } from "@xrf/ui/form/row";
import { ReactElement } from "react";

import { IPathField } from "@/core/ui/form/use-path-field";

interface IPathFormRowProps extends BaseComponentProps {
  label: string;
  description?: string;
  /** Description of the current path, shown when there is no validation error. */
  fact?: Nullable<string>;
  isRequired?: boolean;
  isDisabled?: boolean;
  placeholder?: string;
  field: IPathField;
}

/**
 * Form row with a labelled, validated and remembered path.
 *
 * Submitting the enclosing form commits the path. Outside a form, the screen's own action must commit it.
 */
export function PathFormRow({
  "data-testid": dataTestId = "path-form-row",
  id,
  className,
  label,
  description,
  fact,
  isRequired = true,
  isDisabled,
  placeholder,
  field,
}: IPathFormRowProps): ReactElement {
  useCommitOnSubmit(field.commit);

  return (
    <FormRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={description}
      isRequired={isRequired}
      error={field.error}
      fact={fact}
    >
      {({ "aria-describedby": describedBy, "aria-invalid": isInvalid, id }) => (
        <FilePickerInput
          id={id}
          aria-describedby={describedBy}
          placeholder={placeholder}
          value={field.value}
          isDisabled={isDisabled}
          isInvalid={isInvalid}
          recents={field.recents}
          onSelect={field.select}
          onChange={field.setValue}
          onClear={field.clear}
        />
      )}
    </FormRow>
  );
}
