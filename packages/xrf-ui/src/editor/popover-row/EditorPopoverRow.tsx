import { Optional } from "@xrf/types";
import { ReactElement, ReactNode, useId } from "react";

import { BaseComponentProps } from "#/element-types";
import { ValueReset } from "#/form/value-reset";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";

/** Attributes that name a row's control by its label and describe it by its description. */
export interface IEditorPopoverRowControlProps {
  id: string;
  "aria-labelledby": string;
  "aria-describedby": Optional<string>;
}

export interface IEditorPopoverRowProps extends BaseComponentProps {
  label: string;
  /** What it does, read on hovering the label and by a screen reader, never taking a line of its own. */
  description?: string;
  /** Mutes the label beside a control that changes nothing now. */
  isDisabled?: boolean;
  /** Puts the control under the label, for one too wide to share the row. */
  isStacked?: boolean;
  /** Sets the value back, from a button by the label; omit it while there is nothing to set back. */
  onReset?: () => void;
  /** What the reset sets it back to, its tooltip. */
  resetLabel?: string;
  /** The control, handed the attributes that name and describe it. */
  children: (props: IEditorPopoverRowControlProps) => ReactNode;
}

/**
 * One setting of a toolbar popover in a single row: the label in a column every row shares, the control beside it.
 */
export function EditorPopoverRow({
  "data-testid": dataTestId = "editor-popover-row",
  id,
  className,
  label,
  description,
  isDisabled = false,
  isStacked = false,
  onReset,
  resetLabel = "Reset",
  children,
}: IEditorPopoverRowProps): ReactElement {
  const controlId: string = useId();
  const labelId: string = `${controlId}-label`;
  const descriptionId: Optional<string> = description ? `${controlId}-description` : undefined;

  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn(isStacked ? "flex flex-col gap-1 py-1" : "flex min-h-7 items-center gap-2", className)}
    >
      <div className={cn("flex items-center justify-between gap-1", isStacked ? null : "w-popover-label shrink-0")}>
        <Tooltip describeChild title={description ?? ""} placement={"top-start"}>
          <label
            id={labelId}
            htmlFor={controlId}
            className={cn("min-w-0 grow truncate text-xs", isDisabled ? "text-text-disabled" : "text-text-secondary")}
          >
            {label}
          </label>
        </Tooltip>

        {onReset ? <ValueReset label={resetLabel} isDisabled={isDisabled} onReset={onReset} /> : null}
      </div>

      <div className={"flex min-w-0 flex-1 items-center"}>
        {children({ id: controlId, "aria-labelledby": labelId, "aria-describedby": descriptionId })}
      </div>

      {description ? (
        <span id={descriptionId} className={"sr-only"}>
          {description}
        </span>
      ) : null}
    </div>
  );
}
