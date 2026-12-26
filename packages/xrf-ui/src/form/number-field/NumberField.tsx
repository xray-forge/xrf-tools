import { ChangeEvent, ReactElement, useCallback, useEffect, useState } from "react";

import { BaseComponentProps } from "#/element-types";
import { TextField } from "#/input";

/**
 * Returns whether the text is a complete finite number, unlike `-` or `1e`.
 */
function isNumberText(text: string): boolean {
  return text.trim() !== "" && Number.isFinite(Number(text));
}

export interface INumberFieldProps extends BaseComponentProps {
  label: string;
  value: number;
  isDisabled?: boolean;
  /** Formats a value set from outside; `String` by default. */
  format?: (value: number) => string;
  /** Called with each complete number as it is typed. */
  onCommit: (value: number) => void;
}

/**
 * Number field that keeps incomplete text, such as `-`, and marks it as an error until it is a number.
 */
export function NumberField({
  "data-testid": dataTestId = "number-field",
  id,
  className,
  label,
  value,
  isDisabled = false,
  format = String,
  onCommit,
}: INumberFieldProps): ReactElement {
  const [text, setText] = useState<string>(() => format(value));
  const isNumber: boolean = isNumberText(text);

  const onChange = useCallback(
    (event: ChangeEvent<HTMLInputElement>) => {
      const next: string = event.target.value;

      setText(next);

      if (isNumberText(next)) {
        onCommit(Number(next));
      }
    },
    [onCommit]
  );

  // A value set from outside replaces the text, while a number just typed keeps its spelling.
  useEffect(() => {
    setText((current: string) => (Number(current) === value ? current : format(value)));
  }, [format, value]);

  return (
    <TextField
      data-testid={dataTestId}
      id={id}
      className={className}
      size={"small"}
      type={"number"}
      label={label}
      value={text}
      error={!isNumber}
      disabled={isDisabled}
      slotProps={{ htmlInput: { "aria-label": label, step: "any" } }}
      onChange={onChange}
    />
  );
}
