import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { Checkbox } from "#/form/control";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";

/**
 * Column of checkboxes, headed by an icon.
 */
export interface IEditorPopoverCheckboxColumn {
  id: string;
  /** Name of the column, shown in the icon's tooltip and appended to each checkbox's accessible name. */
  label: string;
  icon: ReactNode;
}

/**
 * Checkbox of a row in one column.
 */
export interface IEditorPopoverCheckboxCell {
  isChecked: boolean;
  isDisabled?: boolean;
  /** Reason the checkbox is disabled, shown in its tooltip. */
  reason?: string;
  onChange: (isChecked: boolean) => void;
}

/**
 * Row of checkboxes, with one cell per column in the same order; a null cell stays blank.
 */
export interface IEditorPopoverCheckboxTableRow {
  id: string;
  label: string;
  /** Description of the row, shown in its name's tooltip. */
  description?: string;
  cells: ReadonlyArray<Nullable<IEditorPopoverCheckboxCell>>;
}

export interface IEditorPopoverCheckboxTableProps extends BaseComponentProps {
  columns: ReadonlyArray<IEditorPopoverCheckboxColumn>;
  rows: ReadonlyArray<IEditorPopoverCheckboxTableRow>;
}

/**
 * Dense table of checkboxes, such as a visibility menu with a row per object kind and a column per switch.
 */
export function EditorPopoverCheckboxTable({
  "data-testid": dataTestId = "editor-popover-checkbox-table",
  id,
  className,
  columns,
  rows,
}: IEditorPopoverCheckboxTableProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-col", className)}>
      <div className={"flex h-6 items-center justify-end text-text-secondary"} aria-hidden={true}>
        {columns.map((column: IEditorPopoverCheckboxColumn) => (
          <Tooltip key={column.id} title={column.label}>
            <span className={"flex w-7 justify-center [&>svg]:text-base"}>{column.icon}</span>
          </Tooltip>
        ))}
      </div>

      {rows.map((row: IEditorPopoverCheckboxTableRow) => (
        <div key={row.id} className={"flex min-h-6 items-center rounded-control hover:bg-action-hover"}>
          <Tooltip describeChild title={row.description ?? ""} placement={"top-start"}>
            <span className={"min-w-0 flex-1 truncate text-sm"}>{row.label}</span>
          </Tooltip>

          {columns.map((column: IEditorPopoverCheckboxColumn, index: number) => {
            const cell: Nullable<IEditorPopoverCheckboxCell> = row.cells[index] ?? null;

            return cell ? (
              <Tooltip key={column.id} title={cell.isDisabled ? (cell.reason ?? "") : ""}>
                <span className={"flex w-7 justify-center"}>
                  <Checkbox
                    className={"p-0.5"}
                    size={"small"}
                    checked={cell.isChecked}
                    disabled={cell.isDisabled}
                    slotProps={{ input: { "aria-label": `${row.label} ${column.label.toLowerCase()}` } }}
                    onChange={(_, checked: boolean) => cell.onChange(checked)}
                  />
                </span>
              </Tooltip>
            ) : (
              <span key={column.id} className={"w-7"} />
            );
          })}
        </div>
      ))}
    </div>
  );
}
