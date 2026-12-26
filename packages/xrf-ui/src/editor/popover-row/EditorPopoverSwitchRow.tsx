import { Optional } from "@xrf/types";
import { ReactElement, useId } from "react";

import { BaseComponentProps } from "#/element-types";
import { Checkbox } from "#/form/control";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";

export interface IEditorPopoverSwitchRowProps extends BaseComponentProps {
  label: string;
  /** Description of the switch, shown in the label's tooltip and read by a screen reader. */
  description?: string;
  isChecked: boolean;
  isDisabled?: boolean;
  /** Whether the row is indented, for a switch that only matters while the one before it is on. */
  isNested?: boolean;
  onChange: (isChecked: boolean) => void;
}

/**
 * Row of a list of switches, such as a visibility menu, with the checkbox before its name.
 */
export function EditorPopoverSwitchRow({
  "data-testid": dataTestId = "editor-popover-switch-row",
  id,
  className,
  label,
  description,
  isChecked,
  isDisabled = false,
  isNested = false,
  onChange,
}: IEditorPopoverSwitchRowProps): ReactElement {
  const controlId: string = useId();
  const labelId: string = `${controlId}-label`;
  const descriptionId: Optional<string> = description ? `${controlId}-description` : undefined;

  return (
    <div id={id} className={cn("flex min-h-7 items-center gap-1", isNested ? "pl-6" : null, className)}>
      <Checkbox
        data-testid={dataTestId}
        id={controlId}
        // Cancels the checkbox's padding, so it starts at the popover's edge.
        className={"-ml-1 p-0.5"}
        size={"small"}
        checked={isChecked}
        disabled={isDisabled}
        slotProps={{ input: { "aria-labelledby": labelId, "aria-describedby": descriptionId } }}
        onChange={(_, checked: boolean) => onChange(checked)}
      />

      <Tooltip describeChild title={description ?? ""} placement={"top-start"}>
        <label
          id={labelId}
          htmlFor={controlId}
          className={cn("min-w-0 flex-1 truncate text-sm", isDisabled ? "text-text-disabled" : null)}
        >
          {label}
        </label>
      </Tooltip>

      {description ? (
        <span id={descriptionId} className={"sr-only"}>
          {description}
        </span>
      ) : null}
    </div>
  );
}
