import { formatCount } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import {
  TranslationFinding,
  TranslationVerifyLanguageSummary,
  TranslationVerifyResult,
} from "@xrf/ipc/types/xrf-translation";
import { CommandResult, CommandResultFindings, ICommandResultStat } from "@xrf/ui/command-result";
import { GridColDef } from "@xrf/ui/data-grid";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { identifierColumn, pathColumn } from "@xrf/ui/table";
import { ReactElement, useMemo } from "react";

type TLanguageRow = TranslationVerifyLanguageSummary & { id: string; complete: number };

/**
 * Finding with its index in the run as the row key, since two findings can be equal.
 */
type TFindingRow = TranslationFinding & { index: number };

/**
 * Describes the result in one line, problems in the game first, then missing translations. A stopped run claims
 * nothing about the sources it did not check.
 *
 * @param result - Result of the run.
 * @param incomplete - Number of languages missing at least one translation.
 * @returns The headline.
 */
function describeHeadline(result: TranslationVerifyResult, incomplete: number): string {
  if (result.outcome === EJobOutcome.CANCELLED) {
    const problems: number = result.engineFindings.length + result.missingTranslationsCount;

    return `Stopped after ${formatCount(result.checkedTranslationsCount)} id(s), ${formatCount(problems)} problem(s) found so far`;
  }

  if (result.engineFindings.length) {
    return `${formatCount(result.engineFindings.length)} problem(s) the game would refuse or show wrong`;
  }

  return result.missingTranslationsCount
    ? `${formatCount(result.missingTranslationsCount)} translation(s) missing across ${formatCount(incomplete)} language(s)`
    : `Every language is complete across ${formatCount(result.checkedTranslationsCount)} id(s)`;
}

export interface ITranslationsVerifyResultProps extends BaseComponentProps {
  result: TranslationVerifyResult;
}

export function TranslationsVerifyResult({
  "data-testid": dataTestId = "translations-verify-result",
  id,
  className,
  result,
}: ITranslationsVerifyResultProps): ReactElement {
  const columns: Array<GridColDef> = useMemo(
    () => [
      pathColumn("file", "File", 260),
      identifierColumn("language", "Language", 120),
      { field: "checked", headerName: "Ids", width: 100, type: "number" },
      { field: "missing", headerName: "Missing", width: 110, type: "number" },
      { field: "complete", headerName: "Complete", width: 120, valueFormatter: (value: number) => `${value}%` },
    ],
    []
  );

  const findingColumns: Array<GridColDef> = useMemo(
    () => [
      identifierColumn("rule", "Rule", 220),
      { field: "message", headerName: "Problem", flex: 1, minWidth: 260 },
      pathColumn("subject", "File", 220),
    ],
    []
  );

  const rows: Array<TLanguageRow> = useMemo(
    () =>
      result.languages.map((summary) => ({
        ...summary,
        id: `${summary.file}:${summary.language}`,
        // A file without ids counts as complete, which avoids a division by zero.
        complete:
          summary.checked === 0 ? 100 : Math.round(((summary.checked - summary.missing) / summary.checked) * 100),
      })),
    [result.languages]
  );

  const findings: Array<TFindingRow> = useMemo(
    () => result.engineFindings.map((finding: TranslationFinding, index: number) => ({ ...finding, index })),
    [result.engineFindings]
  );

  // Only languages are listed: a full tree has 149,979 ids, too many to name.
  const incompleteLanguages: Array<string> = useMemo(
    () =>
      Array.from(
        new Set(result.languages.filter((summary) => summary.missing > 0).map((summary) => summary.language))
      ).sort(),
    [result.languages]
  );

  const stats: Array<ICommandResultStat> = useMemo(
    () => [
      { label: "ids checked", value: result.checkedTranslationsCount },
      {
        label: "missing",
        value: result.missingTranslationsCount,
        tone: result.missingTranslationsCount ? "error" : "success",
      },
      {
        label: "game problems",
        value: result.engineFindings.length,
        tone: result.engineFindings.length ? "error" : "success",
      },
      { label: "files", value: new Set(result.languages.map((summary) => summary.file)).size },
      { label: "languages", value: new Set(result.languages.map((summary) => summary.language)).size },
      {
        label: "incomplete",
        value: incompleteLanguages.length ? incompleteLanguages.join(", ") : "none",
        tone: incompleteLanguages.length ? "error" : "success",
      },
    ],
    [result, incompleteLanguages]
  );

  const isStopped: boolean = result.outcome === EJobOutcome.CANCELLED;

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={describeHeadline(result, incompleteLanguages.length)}
      tone={isStopped ? "info" : result.engineFindings.length || result.missingTranslationsCount ? "error" : "success"}
      isStopped={isStopped}
      stats={stats}
    >
      {findings.length ? (
        <CommandResultFindings<TFindingRow>
          rows={findings}
          columns={findingColumns}
          getRowId={(row) => row.index}
          getSearchText={(row) => `${row.rule} ${row.message} ${row.subject ?? ""}`}
          emptyLabel={"Nothing the game would refuse or mangle."}
          searchPlaceholder={"Filter by rule, problem or file"}
        />
      ) : null}

      <CommandResultFindings<TLanguageRow>
        rows={rows}
        columns={columns}
        getRowId={(row) => row.id}
        getSearchText={(row) => `${row.file} ${row.language}`}
        emptyLabel={
          isStopped ? "No source was checked before the run stopped." : "No translation sources were found to check."
        }
        searchPlaceholder={"Filter by file or language"}
      />
    </CommandResult>
  );
}
