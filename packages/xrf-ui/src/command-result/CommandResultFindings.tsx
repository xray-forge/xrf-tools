import { ReactElement } from "react";

import { GridColDef, GridRowId, GridValidRowModel } from "#/data-grid";
import { DataTable } from "#/table";

interface ICommandResultFindingsProps<T extends GridValidRowModel> {
  rows: Array<T>;
  columns: Array<GridColDef<T>>;
  getRowId: (row: T) => GridRowId;
  /** Returns all searchable text of a row as one string. */
  getSearchText: (row: T) => string;
  emptyLabel: string;
  searchPlaceholder?: string;
  /** Columns hidden by default; the columns panel still offers them. */
  hiddenColumns?: Array<string>;
}

/**
 * Findings of a command as a sortable and filterable table, counted as "findings".
 */
export function CommandResultFindings<T extends GridValidRowModel>({
  rows,
  columns,
  getRowId,
  getSearchText,
  emptyLabel,
  searchPlaceholder = "Filter findings",
  hiddenColumns,
}: ICommandResultFindingsProps<T>): ReactElement {
  return (
    <DataTable<T>
      columns={columns}
      countNoun={"finding"}
      emptyLabel={emptyLabel}
      getRowId={getRowId}
      getSearchText={getSearchText}
      hiddenColumns={hiddenColumns}
      rows={rows}
      searchPlaceholder={searchPlaceholder}
    />
  );
}
