import { CommandResultFindings } from "@xrf/ui/command-result";
import { GridColDef } from "@xrf/ui/data-grid";
import { pathColumn, textColumn } from "@xrf/ui/table";
import { ReactElement, useMemo } from "react";

import { IGamedataFinding } from "@/core/gamedata/lib/gamedata-finding";

interface IGamedataFindingsProps {
  findings: Array<IGamedataFinding>;
  emptyLabel: string;
}

/** The files a decompile or a compile names, as one searchable table of the file, what was found and why. */
export function GamedataFindings({ findings, emptyLabel }: IGamedataFindingsProps): ReactElement {
  const columns: Array<GridColDef<IGamedataFinding>> = useMemo(
    () => [pathColumn("path", "File"), textColumn("finding", "Finding", 120), textColumn("reason", "Why", 420)],
    []
  );

  return (
    <CommandResultFindings<IGamedataFinding>
      rows={findings}
      columns={columns}
      getRowId={(row: IGamedataFinding) => `${row.finding}:${row.path}`}
      getSearchText={(row: IGamedataFinding) => `${row.path} ${row.finding} ${row.reason}`}
      emptyLabel={emptyLabel}
    />
  );
}
