import { ReactElement, useMemo } from "react";

import { GridColDef } from "#/data-grid";
import { pathColumn } from "#/table";

import { CommandResultFindings } from "./CommandResultFindings";

interface ICommandResultPathListProps {
  /** Paths named by the run; each serves as its row's id and search text. */
  paths: ReadonlyArray<string>;
  /** Header of the path column. */
  column: string;
  emptyLabel: string;
  searchPlaceholder: string;
}

/**
 * Paths a command produced or found, as one searchable column.
 */
export function CommandResultPathList({
  paths,
  column,
  emptyLabel,
  searchPlaceholder,
}: ICommandResultPathListProps): ReactElement {
  const columns: Array<GridColDef> = useMemo(() => [pathColumn("path", column)], [column]);
  const rows: Array<{ path: string }> = useMemo(() => paths.map((path: string) => ({ path })), [paths]);

  return (
    <CommandResultFindings<{ path: string }>
      rows={rows}
      columns={columns}
      getRowId={(row) => row.path}
      getSearchText={(row) => row.path}
      emptyLabel={emptyLabel}
      searchPlaceholder={searchPlaceholder}
    />
  );
}
