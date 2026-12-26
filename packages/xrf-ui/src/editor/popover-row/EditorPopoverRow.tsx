import { Optional } from "@xrf/types";
import { ReactElement, ReactNode, useId } from "react";

import { BaseComponentProps } from "#/element-types";
import { ValueReset } from "#/form/value-reset";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";

/**
 * Attributes that link a row's control to its label and description.
 */
export interface IEditorPopoverRowControlProps {
  id: string;
  "aria-labelledby": string;
  "aria-describedby": Optional<string>;
}

export interface IEditorPopoverRowProps extends BaseComponentProps {
  label: string;
  /** Description of the setting, shown in the label's tooltip and read by a screen reader. */
  description?: string;
  /** Whether the label is muted, for a control without effect. */
  isDisabled?: boolean;
  /** Whether the control is under the label at any width. */
  isStacked?: boolean;
  /** Whether the control stays beside the label at any width, for a narrow control. */
  isInline?: boolean;
  /** Resets the value, from a button by the label; omit it while the value is the default. */
  onReset?: () => void;
  /** Tooltip of the reset button, naming the value it restores. */
  resetLabel?: string;
  /** Renders the control, which must take the given attributes. */
  children: (props: IEditorPopoverRowControlProps) => ReactNode;
}

/**
 * Row of a toolbar popover or a panel with one setting: a label in a shared column and a control beside it.
 *
 * In a panel section too narrow for both, the control goes under the label.
 */
export function EditorPopoverRow({
  "data-testid": dataTestId = "editor-popover-row",
  id,
  className,
  label,
  description,
  isDisabled = false,
  isStacked = false,
  isInline = false,
  onReset,
  resetLabel = "Reset",
  children,
}: IEditorPopoverRowProps): ReactElement {
  const controlId: string = useId();
  const isAdaptive: boolean = !isStacked && !isInline;
  const labelId: string = `${controlId}-label`;
  const descriptionId: Optional<string> = description ? `${controlId}-description` : undefined;

  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn(
        "flex",
        isStacked ? "flex-col gap-1 py-1" : "min-h-7 items-center gap-2",
        isAdaptive && "@max-row/section:flex-col @max-row/section:items-stretch",
        isAdaptive && "@max-row/section:gap-1 @max-row/section:py-1",
        className
      )}
    >
      <div
        className={cn(
          "flex items-center justify-between gap-1",
          !isStacked && "w-popover-label shrink-0",
          isAdaptive && "@max-row/section:w-full"
        )}
      >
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
