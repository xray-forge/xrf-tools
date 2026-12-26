import { formatCount, formatDuration } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LtxFinding, LtxProjectVerifyResult } from "@xrf/ipc/types/xrf-ltx-project";
import { CommandResult, CommandResultFindings, ICommandResultStat } from "@xrf/ui/command-result";
import { GridColDef } from "@xrf/ui/data-grid";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { identifierColumn } from "@xrf/ui/table";
import { ReactElement, useMemo } from "react";

import { toFindingMessage } from "@/core/ltx/lib/findings";

/**
 * Finding with its index in the run as the row key, since two findings can be equal.
 */
interface IConfigsVerifyFindingRow extends LtxFinding {
  index: number;
}

/**
 * Describes the result in one line. A stopped run claims nothing about the files it did not read.
 */
function describeHeadline({ outcome, findings, totalFiles }: LtxProjectVerifyResult): string {
  if (outcome === EJobOutcome.CANCELLED) {
    return `Stopped after ${formatCount(totalFiles)} file(s), ${formatCount(findings.length)} problem(s) found so far`;
  }

  return findings.length ? `${formatCount(findings.length)} problem(s) found` : "All sections passed validation";
}

interface IConfigsVerifyResultProps extends BaseComponentProps {
  result: LtxProjectVerifyResult;
}

export function ConfigsVerifyResult({
  "data-testid": dataTestId = "configs-verify-result",
  id,
  className,
  result,
}: IConfigsVerifyResultProps): ReactElement {
  const columns: Array<GridColDef> = useMemo(
    () => [
      identifierColumn("kind", "Kind", 110),
      identifierColumn("section", "Section", 180),
      identifierColumn("field", "Field", 150),
      {
        field: "message",
        headerName: "Problem",
        flex: 1,
        minWidth: 220,
        valueGetter: (_, row: IConfigsVerifyFindingRow) => toFindingMessage(row),
      },
      {
        field: "file",
        headerName: "Location",
        width: 220,
        cellClassName: "monospace",
        valueGetter: (_, row: IConfigsVerifyFindingRow) => row.file ?? row.entry,
      },
    ],
    []
  );

  const findings: Array<IConfigsVerifyFindingRow> = useMemo(
    () => result.findings.map((finding: LtxFinding, index: number) => ({ ...finding, index })),
    [result]
  );

  const stats: Array<ICommandResultStat> = useMemo(
    () => [
      { label: "files", value: result.totalFiles },
      { label: "sections checked", value: result.checkedSections },
      { label: "fields checked", value: result.checkedFields },
      { label: "valid", value: result.validSections, tone: "success" },
      { label: "skipped", value: result.skippedSections },
      { label: "invalid", value: result.invalidSections, tone: result.invalidSections ? "error" : "success" },
      { label: "elapsed", value: formatDuration(result.duration) },
      { label: "opening", value: formatDuration(result.startupDuration) },
    ],
    [result]
  );

  const isStopped: boolean = result.outcome === EJobOutcome.CANCELLED;

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={describeHeadline(result)}
      tone={isStopped ? "info" : findings.length ? "error" : "success"}
      isStopped={isStopped}
      stats={stats}
    >
      <CommandResultFindings<IConfigsVerifyFindingRow>
        rows={findings}
        columns={columns}
        getRowId={(row) => row.index}
        getSearchText={(row) =>
          `${row.kind} ${row.section ?? ""} ${row.field ?? ""} ${row.message} ${row.file ?? ""} ${row.entry}`
        }
        emptyLabel={isStopped ? "Nothing was found before the run stopped." : "Nothing to report."}
        searchPlaceholder={"Filter by section, field or file"}
      />
    </CommandResult>
  );
}
