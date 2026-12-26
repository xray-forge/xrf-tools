import { Nullable } from "@xrf/types";
import { ReactElement } from "react";

import { ToggleButton, ToggleButtonGroup } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { IChoiceFormRowOption } from "#/form/choice-row";

import { EditorPopoverRow, IEditorPopoverRowControlProps } from "./EditorPopoverRow";

export interface IEditorPopoverChoiceRowProps<T extends string> extends BaseComponentProps {
  label: string;
  /** Effect of the setting, shown in the label's tooltip. */
  description?: string;
  options: ReadonlyArray<IChoiceFormRowOption<T>>;
  value: T;
  /** Whether the values stack under the label, for names too long to share a row. */
  isStacked?: boolean;
  isDisabled?: boolean;
  /** Resets the value, from a button by the label; omit it while the value is the default. */
  onReset?: () => void;
  /** Tooltip of the reset button, naming the value it restores. */
  resetLabel?: string;
  onChange: (value: T) => void;
}

/**
 * Row of a toolbar popover that picks one of a few values, all shown as buttons beside the label.
 */
export function EditorPopoverChoiceRow<T extends string>({
  "data-testid": dataTestId = "editor-popover-choice-row",
  id,
  className,
  label,
  description,
  options,
  value,
  isStacked = false,
  isDisabled = false,
  onReset,
  resetLabel,
  onChange,
}: IEditorPopoverChoiceRowProps<T>): ReactElement {
  return (
    <EditorPopoverRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={description}
      isDisabled={isDisabled}
      isStacked={isStacked}
      onReset={onReset}
      resetLabel={resetLabel}
    >
      {(control: IEditorPopoverRowControlProps) => (
        <ToggleButtonGroup
          {...control}
          exclusive={true}
          fullWidth={true}
          orientation={isStacked ? "vertical" : "horizontal"}
          color={"primary"}
          size={"small"}
          value={value}
          onChange={(_, next: Nullable<T>) => {
            if (next !== null) {
              onChange(next);
            }
          }}
        >
          {options.map((option: IChoiceFormRowOption<T>) => (
            <ToggleButton
              key={option.value}
              aria-label={option["aria-label"]}
              className={"min-w-0 px-1 py-0.5 text-xs"}
              value={option.value}
              disabled={isDisabled || option.isDisabled}
            >
              {option.label}
            </ToggleButton>
          ))}
        </ToggleButtonGroup>
      )}
    </EditorPopoverRow>
  );
}
