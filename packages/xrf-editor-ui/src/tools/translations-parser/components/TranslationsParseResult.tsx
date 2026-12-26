import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Finding } from "@xrf/ipc/types/xrf-report";
import { TranslationParseResult } from "@xrf/ipc/types/xrf-translation";
import { Nullable } from "@xrf/types";
import { CommandResult, CommandResultFindings, ICommandResultStat, TCommandResultTone } from "@xrf/ui/command-result";
import { GridColDef } from "@xrf/ui/data-grid";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { identifierColumn, pathColumn } from "@xrf/ui/table";
import { ReactElement, useMemo } from "react";

import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";
import { listTranslationParseFindings } from "@/tools/translations-parser/lib/parse-findings";

/**
 * Describes the run in one line. A dry run writes nothing, although its stats count created and updated files.
 */
function describeHeadline({ outcome, isDryRun, language, stats }: TranslationParseResult): string {
  if (outcome === EJobOutcome.CANCELLED) {
    return isDryRun
      ? `Preview stopped after ${stats.filesRead} table(s)`
      : `Stopped after importing ${stats.entriesRead} entries as '${language}'`;
  }

  return isDryRun
    ? `Preview only — would import ${stats.entriesRead} entries as '${language}'`
    : `Imported ${stats.entriesRead} entries as '${language}'`;
}

export interface ITranslationsParseResultProps extends BaseComponentProps {
  result: TranslationParseResult;
  /** Output directory chosen in the form, or null when none is; a dry run does not offer to open it. */
  outputPath: Nullable<string>;
}

export function TranslationsParseResult({
  "data-testid": dataTestId = "translations-parse-result",
  id,
  className,
  result,
  outputPath,
}: ITranslationsParseResultProps): ReactElement {
  const columns: Array<GridColDef> = useMemo(
    () => [
      pathColumn("subject", "File", 280),
      identifierColumn("ruleId", "Rule", 220),
      { field: "message", headerName: "Detail", flex: 2, minWidth: 320 },
    ],
    []
  );

  const rows: Array<Finding & { id: number }> = useMemo(
    () => listTranslationParseFindings(result).map((finding: Finding, index: number) => ({ ...finding, id: index })),
    [result]
  );

  const stats: Array<ICommandResultStat> = useMemo(
    () => [
      { label: "files read", value: result.stats.filesRead },
      { label: "created", value: result.stats.filesCreated },
      { label: "updated", value: result.stats.filesUpdated },
      { label: "unchanged", value: result.stats.filesUnchanged },
      { label: "inserted", value: result.stats.entriesInserted },
      { label: "filled", value: result.stats.entriesFilled },
      { label: "placeholders", value: result.stats.placeholdersAdded },
      { label: "conflicts", value: result.stats.entriesConflicted },
    ],
    [result.stats]
  );

  const isStopped: boolean = result.outcome === EJobOutcome.CANCELLED;

  // Findings outrank the mode, and a dry run without them is neutral.
  const tone: TCommandResultTone = rows.length > 0 ? "warning" : result.isDryRun ? "info" : "success";

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={describeHeadline(result)}
      tone={tone}
      isStopped={isStopped}
      stats={stats}
      actions={
        outputPath && !result.isDryRun ? (
          <RevealPathButton tool={EToolId.TRANSLATIONS_PARSER} path={outputPath} label={"Show output"} />
        ) : null
      }
    >
      <CommandResultFindings<Finding & { id: number }>
        rows={rows}
        columns={columns}
        getRowId={(row) => row.id}
        getSearchText={(row) => `${row.subject ?? ""} ${row.ruleId} ${row.message}`}
        emptyLabel={
          isStopped ? "Nothing was found before the run stopped." : "Every string table was read without complaint."
        }
        searchPlaceholder={"Filter findings"}
      />
    </CommandResult>
  );
}
