import { formatBytes, formatCount, formatDuration } from "@xrf/format";
import { LevelBuildResult } from "@xrf/ipc/types/xrf-editor-levels";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LevelCompileStepReport } from "@xrf/ipc/types/xrf-level-compiler";
import { ELevelExportedPrevious, LevelBuildReport, LevelExportedFile } from "@xrf/ipc/types/xrf-level-rawdata";
import { Nullable } from "@xrf/types";
import { CommandResult, CommandResultPathList, ICommandResultStat } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { LevelSceneFindings } from "@/core/level/components/findings/LevelSceneFindings";
import {
  getRayTraceStats,
  hasRayTraceFallback,
  IRayTraceUse,
  listReportRayTraceUses,
} from "@/core/level/lib/compiler/ray-trace-use";
import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";
import { describeBuildHeadline } from "@/tools/level-compiler/lib/describe-build-headline";

import { LevelBuildSpawnAction } from "./LevelBuildSpawnAction";

const PREVIOUS_LABELS: Record<ELevelExportedPrevious, string> = {
  [ELevelExportedPrevious.NEW]: "new",
  [ELevelExportedPrevious.SAME]: "unchanged",
  [ELevelExportedPrevious.CHANGED]: "replaced",
};

/** How many of the files written stand to what was there before as `previous` says. */
function countFilesBy(files: ReadonlyArray<LevelExportedFile>, previous: ELevelExportedPrevious): number {
  return files.filter((file: LevelExportedFile) => file.previous === previous).length;
}

interface ILevelBuildResultViewProps extends BaseComponentProps {
  result: LevelBuildResult;
  /** Where the run was told to write, to reveal it; the report's paths are display text. */
  outputPath: Nullable<string>;
  /** Game data the form named, handed to the spawn compiler only where a compile ran and read it. */
  gamedata: Nullable<string>;
}

/**
 * What a build wrote: files with size and what they replaced, files it removed, the geometry counted, parts refused.
 */
export function LevelBuildResultView({
  "data-testid": dataTestId = "level-build-result",
  id,
  className,
  result,
  outputPath,
  gamedata,
}: ILevelBuildResultViewProps): ReactElement {
  const report: Nullable<LevelBuildReport> = result.report;

  const uses: Array<IRayTraceUse> = useMemo(() => listReportRayTraceUses(result.compile), [result.compile]);

  const stats: Array<ICommandResultStat> = useMemo(() => {
    if (!report) {
      return [];
    }

    return [
      { label: "files", value: report.files.length },
      { label: "new", value: countFilesBy(report.files, ELevelExportedPrevious.NEW) },
      { label: "replaced", value: countFilesBy(report.files, ELevelExportedPrevious.CHANGED) },
      { label: "removed", value: report.removed.length },
      { label: "faces", value: formatCount(report.geometry?.faces ?? 0) },
      { label: "lights", value: formatCount(report.geometry?.staticLights ?? 0) },
      { label: "refused", value: report.findings.length },
      ...(result.compile?.steps ?? []).map((step: LevelCompileStepReport) => ({
        label: step.step,
        value: formatDuration(step.duration),
      })),
      ...getRayTraceStats(uses),
    ];
  }, [report, result.compile, uses]);

  const isCompileStopped: boolean = result.outcome === EJobOutcome.CANCELLED;

  const files: Array<string> = useMemo(
    () => [
      ...(report?.files ?? []).map(
        (file: LevelExportedFile) => `${file.name} (${formatBytes(file.size)}, ${PREVIOUS_LABELS[file.previous]})`
      ),
      // Files an earlier build wrote that this forced one took away.
      ...(report?.removed ?? []).map((name: string) => `${name} (removed)`),
    ],
    [report]
  );

  if (!report) {
    return (
      <CommandResult
        data-testid={dataTestId}
        id={id}
        className={className}
        headline={"Stopped before writing; nothing was written"}
        tone={"warning"}
        stats={[]}
      />
    );
  }

  return (
    <CommandResult
      data-testid={dataTestId}
      id={id}
      className={className}
      headline={describeBuildHeadline(report, result.compile, isCompileStopped)}
      tone={report.findings.length > 0 || isCompileStopped || hasRayTraceFallback(uses) ? "warning" : "success"}
      stats={stats}
      actions={
        <>
          <RevealPathButton tool={EToolId.LEVEL_COMPILER} path={outputPath} label={"Show level"} />
          <LevelBuildSpawnAction level={outputPath} gamedata={result.compile ? gamedata : null} />
        </>
      }
    >
      <CommandResultPathList
        paths={files}
        column={"File"}
        emptyLabel={"Nothing was written."}
        searchPlaceholder={"Filter by file"}
      />

      {report.findings.length > 0 ? (
        <LevelSceneFindings findings={report.findings} emptyLabel={"Every part was built."} />
      ) : null}
    </CommandResult>
  );
}
