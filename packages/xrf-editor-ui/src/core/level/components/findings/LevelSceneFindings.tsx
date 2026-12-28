import { LevelSceneFinding } from "@xrf/ipc/types/xray-level-rawdata";
import { CommandResultFindings } from "@xrf/ui/command-result";
import { GridColDef } from "@xrf/ui/data-grid";
import { pathColumn } from "@xrf/ui/table";
import { ReactElement, useMemo } from "react";

interface ILevelSceneFindingRow extends LevelSceneFinding {
  /** Position in the run's list, which keeps rows unique when two findings name the same object and file. */
  index: number;
}

interface ILevelSceneFindingsProps {
  findings: Array<LevelSceneFinding>;
  /** Text shown for an empty list, such as "Nothing was left out of the scene.". */
  emptyLabel: string;
}

/**
 * Searchable list of the objects a level decompile or build left out, with their files and reasons.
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
