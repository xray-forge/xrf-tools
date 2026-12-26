import { formatBytes, formatDuration } from "@xrf/format";
import { ArchivePatchClass, ArchivePatchResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";
import { CommandResult, CommandResultFindings, ICommandResultStat } from "@xrf/ui/command-result";
import { GridColDef, GridRenderCellParams } from "@xrf/ui/data-grid";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { pathColumn } from "@xrf/ui/table";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useMemo } from "react";

import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";
import { describePatchHeadline } from "@/tools/archives-patcher/lib/describe-patch-headline";
import { listIncompletePatchVolumes } from "@/tools/archives-patcher/lib/incomplete-patch-volumes";
import { type IPatchChangeRow, toPatchChangeRows } from "@/tools/archives-patcher/lib/patch-change-rows";

const CHANGE_LABELS: Record<ArchivePatchClass, string> = {
  added: "Added",
  modified: "Modified",
};

/**
 * Columns hidden by default. The origin repeats one of two roots on every row when both sides are loose.
 */
const HIDDEN_COLUMNS: Array<string> = ["origin"];

interface IArchivesPatchResultProps extends BaseComponentProps {
  result: ArchivePatchResult;
  /** Output directory of the run, for revealing what it wrote. */
  outputPath: Nullable<string>;
}

export function ArchivesPatchResult({
  "data-testid": dataTestId = "archives-patch-result",
  id,
  className,
  result,
  outputPath,
}: IArchivesPatchResultProps): ReactElement {
  const rows: Array<IPatchChangeRow> = useMemo(() => toPatchChangeRows(result), [result]);

  const columns: Array<GridColDef<IPatchChangeRow>> = useMemo(
    () => [
      {
        field: "class",
        headerName: "Change",
        width: 110,
        renderCell: (params: GridRenderCellParams<IPatchChangeRow>) => (
          <div
            className={cn("flex h-full items-center", params.row.class === "added" ? "text-success" : "text-warning")}
          >
            {CHANGE_LABELS[params.row.class]}
          </div>
        ),
      },
      {
        field: "size",
        headerName: "Size",
        width: 100,
        // The column sorts by the byte count; as text, "9 KB" would sort above "1 MB".
        type: "number",
        valueFormatter: (value: number) => formatBytes(value),
        cellClassName: "monospace",
      },
      pathColumn("name", "Entry"),
      pathColumn("origin", "Read from", 240),
    ],
    []
  );

  const isStopped: boolean = result.outcome === EJobOutcome.CANCELLED;
  const isPublished: boolean = result.publication.kind === "published" && !isStopped;

  const stats: Array<ICommandResultStat> = useMemo(
    () => [
      { label: "added", value: result.added.length },
      { label: "modified", value: result.modified.length },
      { label: "unchanged", value: result.unchanged },
      // A comparison knows this size too, before anything is written.
      { label: isPublished ? "carried" : "to carry", value: formatBytes(result.sizeCarried) },
      { label: "payloads read", value: result.payloadsRead },
      { label: "compare", value: formatDuration(result.compareDuration) },
      { label: "elapsed", value: formatDuration(result.duration) },
    ],
    [isPublished, result]
  );

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={describePatchHeadline(result)}
      tone={listIncompletePatchVolumes(result).length ? "warning" : "success"}
      isStopped={isStopped}
      stats={stats}
      actions={
        isPublished ? <RevealPathButton tool={EToolId.ARCHIVES_PATCHER} path={outputPath} label={"Show patch"} /> : null
      }
    >
      <CommandResultFindings<IPatchChangeRow>
        rows={rows}
        columns={columns}
        getRowId={(row) => `${row.class}:${row.name}`}
        getSearchText={(row) => row.name}
        hiddenColumns={HIDDEN_COLUMNS}
        emptyLabel={
          isStopped ? "No difference was found before the run stopped." : "Nothing differs between the two sides."
        }
        searchPlaceholder={"Filter by entry"}
      />
    </CommandResult>
  );
}
