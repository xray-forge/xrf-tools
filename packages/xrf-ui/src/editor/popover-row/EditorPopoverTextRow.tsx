import { ChangeEvent, ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { TextField } from "#/input";
import { POPOVER_INPUT_SX } from "#/theme/sx";

import { EditorPopoverRow, IEditorPopoverRowControlProps } from "./EditorPopoverRow";

export interface IEditorPopoverTextRowProps extends BaseComponentProps {
  label: string;
  /** Description of the value, shown in the label's tooltip and read by a screen reader. */
  description?: string;
  /**
   * Current value. In a number field, pass a number so React keeps a half-typed `0.0`; an empty string shows an empty
   * field.
   */
  value: string | number;
  /** Kind of field; a number field also steps by the arrow keys, but still returns the typed text. */
  type?: "text" | "number";
  /** Whether the value can be selected but not edited, such as one that another file owns. */
  isReadOnly?: boolean;
  isDisabled?: boolean;
  /** Called with the typed text; without it the row is read-only. */
  onChange?: (value: string) => void;
  /** Called when the field loses focus. */
  onBlur?: () => void;
}

/**
 * Row of a toolbar popover or a panel with a typed value.
 */
export function EditorPopoverTextRow({
  "data-testid": dataTestId = "editor-popover-text-row",
  id,
  className,
  label,
  description,
  value,
  type = "text",
  isReadOnly = false,
  isDisabled = false,
  onChange,
  onBlur,
}: IEditorPopoverTextRowProps): ReactElement {
  return (
    <EditorPopoverRow id={id} className={className} label={label} description={description} isDisabled={isDisabled}>
      {({
        id: controlId,
        "aria-labelledby": labelId,
        "aria-describedby": descriptionId,
      }: IEditorPopoverRowControlProps) => (
        <TextField
          data-testid={dataTestId}
          id={controlId}
          fullWidth
          size={"small"}
          type={type}
          value={value}
          disabled={isDisabled}
          slotProps={{
            input: { readOnly: isReadOnly || !onChange, sx: POPOVER_INPUT_SX },
            htmlInput: {
              "aria-labelledby": labelId,
              "aria-describedby": descriptionId,
              spellCheck: false,
              step: type === "number" ? "any" : undefined,
            },
          }}
          onChange={(event: ChangeEvent<HTMLInputElement>) => onChange?.(event.target.value)}
          onBlur={onBlur}
        />
      )}
    </EditorPopoverRow>
  );
}
