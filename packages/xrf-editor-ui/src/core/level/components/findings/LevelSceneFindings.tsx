import { LevelSceneFinding } from "@xrf/ipc/types/xrf-level-rawdata";
import { CommandResultFindings } from "@xrf/ui/command-result";
import { GridColDef } from "@xrf/ui/data-grid";
import { pathColumn } from "@xrf/ui/table";
import { ReactElement, useMemo } from "react";

interface ILevelSceneFindingRow extends LevelSceneFinding {
  /** The row's place in the run's list, since two findings may name the same object of the same file. */
  index: number;
}

interface ILevelSceneFindingsProps {
  findings: Array<LevelSceneFinding>;
  /** What the list is of when it is empty, such as "Nothing was left out of the scene.". */
  emptyLabel: string;
}

/**
 * What a level decompile or build left out: a searchable row per object, with its file and why.
 */
export function LevelSceneFindings({ findings, emptyLabel }: ILevelSceneFindingsProps): ReactElement {
  const rows: Array<ILevelSceneFindingRow> = useMemo(
    () => findings.map((finding: LevelSceneFinding, index: number) => ({ ...finding, index })),
    [findings]
  );

  const columns: Array<GridColDef<ILevelSceneFindingRow>> = useMemo(
    () => [
      pathColumn("file", "File", 160),
      pathColumn("object", "Object", 260),
      { field: "reason", headerName: "Why", flex: 1 },
    ],
    []
  );

  return (
    <CommandResultFindings<ILevelSceneFindingRow>
      rows={rows}
      columns={columns}
      getRowId={(row) => row.index}
      getSearchText={(row) => `${row.file} ${row.object} ${row.reason}`}
      emptyLabel={emptyLabel}
      searchPlaceholder={"Filter by file, object or reason"}
    />
  );
}
