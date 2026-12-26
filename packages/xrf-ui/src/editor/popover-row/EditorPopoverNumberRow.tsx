import { Nullable } from "@xrf/types";
import { ReactElement, useCallback, useEffect, useState } from "react";

import { BaseComponentProps } from "#/element-types";

import { EditorPopoverTextRow } from "./EditorPopoverTextRow";

export interface IEditorPopoverNumberRowProps extends BaseComponentProps {
  label: string;
  /** Description of the value, shown in the label's tooltip and read by a screen reader. */
  description?: string;
  /** Current number; null shows an empty field, as for a non-finite value from a file. */
  value: Nullable<number>;
  /** Whether the value can be selected but not edited, such as one that another file owns. */
  isReadOnly?: boolean;
  isDisabled?: boolean;
  /** Called with each finite number typed; without it the row is read-only. */
  onChange?: (value: number) => void;
}

/**
 * Formats a number for the field, empty for null.
 */
function toText(value: Nullable<number>): string {
  return value === null ? "" : String(value);
}

/**
 * Row of a toolbar popover or a panel with a typed number, laid out as `EditorPopoverTextRow`.
 *
 * An empty field or a lone minus sign does not call `onChange`.
 */
export function EditorPopoverNumberRow({
  "data-testid": dataTestId = "editor-popover-number-row",
  id,
  className,
  label,
  description,
  value,
  isReadOnly = false,
  isDisabled = false,
  onChange,
}: IEditorPopoverNumberRowProps): ReactElement {
  // Holds the typed text, because a field controlled by the number would revert an empty text or a lone minus sign on
  // each keystroke.
  const [text, setText] = useState<string>(() => toText(value));

  // Shows the owner's number, unless the typed text already spells it.
  const reconcile = useCallback(
    () => setText((current: string) => (current.trim() && Number(current) === value ? current : toText(value))),
    [value]
  );

  useEffect(reconcile, [reconcile]);

  const onTextChange = useCallback(
    (typed: string) => {
      const parsed: number = Number(typed);

      setText(typed);

      // An empty text parses to zero, so it is checked before the number.
      if (onChange && typed.trim() && Number.isFinite(parsed)) {
        onChange(parsed);
      }
    },
    [onChange]
  );

  return (
    <EditorPopoverTextRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={description}
      type={"number"}
      value={text}
      isReadOnly={isReadOnly}
      isDisabled={isDisabled}
      onChange={onChange ? onTextChange : undefined}
      // An unfinished or refused edit shows the owner's value again.
      onBlur={reconcile}
    />
  );
}
