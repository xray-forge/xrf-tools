import { ReactElement } from "react";

import { Button } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { AddIcon } from "#/icons/add";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEditableListProps extends BaseComponentProps {
  addLabel: string;
  emptyLabel: string;
  isDisabled?: boolean;
  onAdd: () => void;
  children: Array<ReactElement>;
}

/**
 * List of editable rows with an empty state and an add action.
 */
export function EditableList({
  "data-testid": dataTestId,
  id,
  className,
  addLabel,
  emptyLabel,
  isDisabled,
  onAdd,
  children,
}: IEditableListProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col gap-2", className)}>
      {children.length ? (
        children
      ) : (
        <Typography variant={"body2"} color={"text.secondary"}>
          {emptyLabel}
        </Typography>
      )}

      <div>
        <Button size={"small"} disabled={isDisabled} startIcon={<AddIcon />} onClick={onAdd}>
          {addLabel}
        </Button>
      </div>
    </div>
  );
}
