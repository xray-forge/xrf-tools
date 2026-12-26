import { Optional } from "@xrf/types";
import { ReactElement, ReactNode, useId } from "react";

import { EditorIconAction } from "#/editor/icon-action";
import { EditorPopoverNote } from "#/editor/popover-row";
import { BaseComponentProps } from "#/element-types";
import { Checkbox } from "#/form/control";
import { RestartAltIcon } from "#/icons/restart-alt";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";
import { Typography } from "#/typography";

export interface IEditorPopoverGroupSectionProps extends BaseComponentProps {
  /** Name of the section and of its toggle. */
  label: string;
  /** Effect of the section, shown in its name's tooltip; while disabled, the reason, shown under the name. */
  description?: string;
  /** Description of the current mode, always shown under the heading. */
  note?: string;
  isOn?: boolean;
  isDisabled?: boolean;
  /** Flips the section, from a checkbox before its name; without it the section is a titled list of rows. */
  onToggle?: () => void;
  /** Icon actions on the whole section, in its heading before the reset button. */
  actions?: ReactNode;
  /** Resets the section's settings, from a button in its heading; omit it while nothing differs from the default. */
  onReset?: () => void;
  /** Tooltip of the reset button, naming the values it restores. */
  resetLabel?: string;
  /** Settings of the section, each an `EditorPopoverRow`. */
  children?: ReactNode;
}

/**
 * Headed section of a toolbar popover's settings, divided from the one before it.
 */
export function EditorPopoverGroupSection({
  "data-testid": dataTestId = "editor-popover-group-section",
  id,
  className,
  label,
  description,
  note,
  isOn = false,
  isDisabled = false,
  onToggle,
  actions,
  onReset,
  resetLabel = "Reset",
  children,
}: IEditorPopoverGroupSectionProps): ReactElement {
  const controlId: string = useId();
  const labelId: string = `${controlId}-label`;
  const descriptionId: Optional<string> = description ? `${controlId}-description` : undefined;

  return (
    <div
      data-testid={dataTestId}
      aria-labelledby={labelId}
      id={id}
      role={"group"}
      className={cn(
        "flex flex-col border-t border-divider pt-1.5 first-of-type:border-t-0 first-of-type:pt-0",
        className
      )}
    >
      <div className={"flex min-h-8 items-center gap-1"}>
        {onToggle ? (
          <Checkbox
            id={controlId}
            // Cancels the checkbox's padding, so it starts at the popover's edge.
            className={"-ml-1 p-0.5"}
            size={"small"}
            checked={isOn}
            disabled={isDisabled}
            slotProps={{ input: { "aria-labelledby": labelId, "aria-describedby": descriptionId } }}
            onChange={onToggle}
          />
        ) : null}

        <Tooltip describeChild title={isDisabled ? "" : (description ?? "")} placement={"top-start"}>
          <Typography
            id={labelId}
            className={"min-w-0 flex-1 truncate"}
            component={onToggle ? "label" : "h3"}
            htmlFor={onToggle ? controlId : undefined}
            variant={"subtitle2"}
          >
            {label}
          </Typography>
        </Tooltip>

        {actions}

        {onReset ? (
          <EditorIconAction
            label={`${label}: ${resetLabel}`}
            description={resetLabel}
            icon={<RestartAltIcon />}
            onClick={onReset}
          />
        ) : null}
      </div>

      {description && isDisabled ? (
        <EditorPopoverNote id={descriptionId}>{description}</EditorPopoverNote>
      ) : description ? (
        <span id={descriptionId} className={"sr-only"}>
          {description}
        </span>
      ) : null}

      {note ? <EditorPopoverNote>{note}</EditorPopoverNote> : null}

      {children ? <div className={"flex flex-col pb-1"}>{children}</div> : null}
    </div>
  );
}
