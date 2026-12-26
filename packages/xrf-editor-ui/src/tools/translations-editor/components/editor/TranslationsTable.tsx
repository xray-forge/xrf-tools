import { Nullable } from "@xrf/types";
import {
  DataGrid,
  GridColDef,
  GridPaginationModel,
  GridRenderCellParams,
  GridRowParams,
  useGridApiRef,
} from "@xrf/ui/data-grid";
import { EditorFilterInput } from "@xrf/ui/editor/filter-input";
import { Tooltip } from "@xrf/ui/overlay";
import { pathColumn } from "@xrf/ui/table";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useEffect, useEffectEvent, useMemo, useState } from "react";

/**
 * Table row of one entry, with its texts in the reference and target languages.
 */
export interface ITranslationRow {
  id: string;
  reference: Nullable<string>;
  target: Nullable<string>;
  isEdited: boolean;
  error: Nullable<string>;
}

const EDITED_ROW_CLASS: string = "xrf-translation-row-edited";

const PAGE_SIZES: Array<number> = [100, 250, 500];

function renderValue(value: Nullable<string>): ReactElement {
  // Null is not an empty text: the engine shows the id instead, so the gap is marked.
  if (value === null) {
    return (
      <Typography className={"text-text-disabled italic"} variant={"body2"}>
        not translated
      </Typography>
    );
  }

  return (
    <Typography className={"truncate"} variant={"body2"}>
      {value}
    </Typography>
  );
}

export interface ITranslationsTableProps {
  rows: Array<ITranslationRow>;
  targetLanguage: string;
  isDisabled?: boolean;
  onCommit: (id: string, value: string) => void;
  onSelect: (id: string) => void;
  selectedId: Nullable<string>;
  /** Counter that changes when an undo or a redo shows the selected entry, which scrolls it into view again. */
  revealed: number;
}

// todo: Split the file.
export function TranslationsTable({
  rows,
  targetLanguage,
  isDisabled,
  onCommit,
  onSelect,
  selectedId,
  revealed,
}: ITranslationsTableProps): ReactElement {
  const apiRef = useGridApiRef();

  const [search, setSearch] = useState<string>("");
  const [pagination, setPagination] = useState<GridPaginationModel>({ page: 0, pageSize: PAGE_SIZES[0] });

  const filtered: Array<ITranslationRow> = useMemo(() => {
    const query: string = search.trim().toLowerCase();

    if (!query) {
      return rows;
    }

    return rows.filter(
      (row: ITranslationRow) =>
        row.id.toLowerCase().includes(query) ||
        (row.reference ?? "").toLowerCase().includes(query) ||
        (row.target ?? "").toLowerCase().includes(query)
    );
  }, [rows, search]);

  const columns: Array<GridColDef> = useMemo(
    () => [
      pathColumn("id", "Id", 220),
      {
        field: "reference",
        headerName: "Reference",
        flex: 1,
        minWidth: 260,
        sortable: false,
        renderCell: (params: GridRenderCellParams<ITranslationRow>) => renderValue(params.row.reference),
      },
      {
        field: "target",
        headerName: `Target · ${targetLanguage}`,
        flex: 1,
        minWidth: 260,
        sortable: false,
        editable: !isDisabled,
        valueGetter: (_, row: ITranslationRow) => row.target ?? "",
        renderCell: (params: GridRenderCellParams<ITranslationRow>) =>
          params.row.error ? (
            <Tooltip describeChild title={params.row.error}>
              <div className={"flex w-full items-center text-error"}>{renderValue(params.row.target)}</div>
            </Tooltip>
          ) : (
            renderValue(params.row.target)
          ),
      },
    ],
    [isDisabled, targetLanguage]
  );

  // Scrolls to a selected row, which can be on another page or hidden by the filter; a filter hiding it is cleared.
  const onSelected = useEffectEvent((id: string) => {
    if (!filtered.some((row: ITranslationRow) => row.id === id)) {
      if (!rows.some((row: ITranslationRow) => row.id === id)) {
        return;
      }

      setSearch("");
    }

    // Waits until the grid has the row, whose place in the grid's sorted order gives the page.
    requestAnimationFrame(() => {
      const index: number = apiRef.current?.getSortedRowIds().indexOf(id) ?? -1;

      if (index < 0) {
        return;
      }

      setPagination((current: GridPaginationModel) => ({ ...current, page: Math.floor(index / current.pageSize) }));
      // Waits until that page is drawn.
      requestAnimationFrame(() => apiRef.current?.scrollToIndexes({ rowIndex: index % pagination.pageSize }));
    });
  });

  // Runs only for a new selection or reveal, so later paging and filtering by hand stay.
  useEffect(() => {
    if (selectedId) {
      onSelected(selectedId);
    }
  }, [selectedId, revealed]);

  return (
    <div className={"flex min-h-0 grow flex-col gap-2"}>
      <div className={"max-w-80"}>
        <EditorFilterInput
          ariaLabel={"Filter translations"}
          query={search}
          placeholder={"Filter by id or text"}
          onQueryChange={setSearch}
        />
      </div>

      <DataGrid
        apiRef={apiRef}
        className={"min-h-0 grow"}
        rows={filtered}
        columns={columns}
        getRowId={(row: ITranslationRow) => row.id}
        density={"compact"}
        disableRowSelectionOnClick={false}
        rowSelectionModel={selectedId ? { type: "include", ids: new Set([selectedId]) } : undefined}
        paginationModel={pagination}
        pageSizeOptions={PAGE_SIZES}
        onPaginationModelChange={setPagination}
        sx={{ [`& .${EDITED_ROW_CLASS}`]: { backgroundColor: "action.hover" } }}
        getRowClassName={(params: GridRowParams<ITranslationRow>) => (params.row.isEdited ? EDITED_ROW_CLASS : "")}
        processRowUpdate={(updated: ITranslationRow, original: ITranslationRow) => {
          if (updated.target !== original.target) {
            onCommit(updated.id, updated.target ?? "");
          }

          return updated;
        }}
        onRowClick={(params: GridRowParams<ITranslationRow>) => onSelect(params.row.id)}
      />
    </div>
  );
}
