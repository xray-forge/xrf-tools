import { formatCount, formatDuration } from "@xrf/format";
import { ReactElement, useMemo } from "react";

import { BaseComponentProps } from "#/element-types";

import { CommandResult, ICommandResultStat, TCommandResultTone } from "./CommandResult";
import { CommandResultPathList } from "./CommandResultPathList";

/**
 * Result of a formatting command over a tree, for any format.
 */
export interface IFormatCommandOutcome {
  totalFiles: number;
  validFiles: number;
  invalidFiles: number;
  /** Items that were rewritten, or would be in check mode. */
  toFormat: Array<string>;
  duration: number;
  startupDuration: number;
}

/**
 * Nouns for the formatted items, so one view suits every tool.
 */
export interface IFormatCommandNouns {
  /** Singular in lower case, such as `file`. */
  item: string;
  /** Column header of the list, such as `File`. */
  column: string;
  /** Plural for the headline of a clean run, such as `files`. */
  everything: string;
}

/**
 * Describes the run in one line.
 */
function describeHeadline(
  { totalFiles, invalidFiles }: IFormatCommandOutcome,
  nouns: IFormatCommandNouns,
  isCheck: boolean,
  isStopped: boolean
): string {
  if (isStopped) {
    const invalid: string = `${formatCount(invalidFiles)} ${isCheck ? "not correctly formatted" : "rewritten"}`;

    return `Stopped after ${formatCount(totalFiles)} ${nouns.item}(s), ${invalid}`;
  }

  if (!invalidFiles) {
    return `All ${nouns.everything} are correctly formatted`;
  }

  return isCheck
    ? `${invalidFiles} ${nouns.item}(s) are not correctly formatted`
    : `Formatted ${invalidFiles} ${nouns.item}(s)`;
}

interface IFormatCommandResultProps extends BaseComponentProps {
  isCheck: boolean;
  /** Whether the run was cancelled, so the result covers only the items read before that. */
  isStopped: boolean;
  nouns: IFormatCommandNouns;
  result: IFormatCommandOutcome;
}

/**
 * Result of a formatting run: its counts, timings and each item needing or given formatting.
 */
export function FormatCommandResult({
  "data-testid": dataTestId = "format-command-result",
  id,
  className,
  isCheck,
  isStopped,
  nouns,
  result,
}: IFormatCommandResultProps): ReactElement {
  // An item needing formatting is a failure in check mode and finished work in write mode.
  const tone: TCommandResultTone = result.invalidFiles ? (isCheck ? "error" : "warning") : "success";

  const stats: Array<ICommandResultStat> = useMemo(
    () => [
      { label: `${nouns.item}s`, value: result.totalFiles },
      { label: "valid", value: result.validFiles, tone: "success" },
      { label: isCheck ? "need formatting" : "formatted", value: result.invalidFiles, tone },
      { label: "elapsed", value: formatDuration(result.duration) },
      { label: "opening", value: formatDuration(result.startupDuration) },
    ],
    [isCheck, nouns.item, result, tone]
  );

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={describeHeadline(result, nouns, isCheck, isStopped)}
      tone={isStopped ? "info" : tone}
      isStopped={isStopped}
      stats={stats}
    >
      <CommandResultPathList
        paths={result.toFormat}
        column={nouns.column}
        emptyLabel={isStopped ? "Nothing was found before the run stopped." : "Nothing to format."}
        searchPlaceholder={`Filter by ${nouns.item}`}
      />
    </CommandResult>
  );
}
