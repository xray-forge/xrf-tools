import { Nullable, Optional } from "@xrf/types";
import { ReactElement, ReactNode, useId } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

/**
 * Attributes that link a control or group to its row's label and messages.
 */
export interface IFormRowControlProps {
  "aria-describedby": Optional<string>;
  "aria-invalid": boolean;
  "aria-labelledby": string;
  id: string;
}

interface IFormRowProps extends BaseComponentProps {
  label: string;
  description?: string;
  isRequired?: boolean;
  error?: Nullable<string>;
  /**
   * Neutral fact about the current value, shown under the control, such as that a directory is a game installation.
   *
   * An error replaces it when both are present.
   */
  fact?: Nullable<string>;
  /** Id that replaces the generated one, or names a control composed by hand. */
  controlId?: string;
  /**
   * Whether the control sits beside the label instead of under it.
   */
  isInline?: boolean;
  /** Whether the row labels a group through ARIA instead of one input through a native label. */
  isGroup?: boolean;
  /** Content, or a function that receives the accessibility attributes for the control. */
  children: ReactNode | ((props: IFormRowControlProps) => ReactNode);
}

/**
 * Labelled form row with an optional description and a message.
 */
export function FormRow({
  "data-testid": dataTestId = "form-row",
  id,
  className,
  label,
  description,
  isRequired = true,
  error,
  fact,
  controlId,
  isInline,
  isGroup = false,
  children,
}: IFormRowProps): ReactElement {
  const generatedId: string = useId();
  const fieldId: string = controlId ?? generatedId;
  const labelId: string = `${fieldId}-label`;
  const message: Nullable<string> = error || fact || null;
  const descriptionId: Optional<string> = description ? `${fieldId}-description` : undefined;
  const messageId: Optional<string> = message ? `${fieldId}-message` : undefined;
  const describedBy: Optional<string> = [descriptionId, messageId].filter(Boolean).join(" ") || undefined;

  const heading: ReactElement = (
    <div className={"min-w-0"}>
      <Typography
        id={labelId}
        className={"block"}
        component={isGroup ? "span" : "label"}
        htmlFor={isGroup ? undefined : typeof children === "function" ? fieldId : controlId}
        variant={"subtitle2"}
      >
        {label}

        {isRequired ? null : (
          <Typography className={"ml-1.5 text-text-secondary"} component={"span"} variant={"caption"}>
            Optional
          </Typography>
        )}
      </Typography>

      {description ? (
        <Typography id={descriptionId} className={"block text-text-secondary"} variant={"caption"}>
          {description}
        </Typography>
      ) : null}
    </div>
  );

  return (
    <div
      data-testid={dataTestId}
      data-form-row={isInline ? "inline" : "stacked"}
      id={id}
      className={cn(isInline ? "flex items-center justify-between gap-4" : "flex flex-col gap-1.5", className)}
    >
      {heading}

      <div className={isInline ? "min-w-0 shrink-0" : "min-w-0"}>
        {typeof children === "function"
          ? children({
              id: fieldId,
              "aria-describedby": describedBy,
              "aria-invalid": Boolean(error),
              "aria-labelledby": labelId,
            })
          : children}
      </div>

      {message ? (
        <Typography id={messageId} className={error ? "text-error" : "text-text-secondary"} variant={"caption"}>
          {message}
        </Typography>
      ) : null}
    </div>
  );
}
