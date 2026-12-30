import { formatBytes, formatCount, formatDuration } from "@xrf/format";
import { LevelCompileStepReport } from "@xrf/ipc/types/xray-level-compiler";
import { ELevelExportedPrevious, LevelBuildReport, LevelExportedFile } from "@xrf/ipc/types/xray-level-rawdata";
import { LevelBuildResult } from "@xrf/ipc/types/xrf-editor-levels";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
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
import { describeBuildHeadline } from "@/tools/xray-level-compiler/lib/describe-build-headline";

import { LevelBuildSpawnAction } from "./LevelBuildSpawnAction";

const PREVIOUS_LABELS: Record<ELevelExportedPrevious, string> = {
  [ELevelExportedPrevious.NEW]: "new",
  [ELevelExportedPrevious.SAME]: "unchanged",
  [ELevelExportedPrevious.CHANGED]: "replaced",
};

/**
 * Counts the written files whose previous state is the given one.
 */
function countFilesBy(files: ReadonlyArray<LevelExportedFile>, previous: ELevelExportedPrevious): number {
  return files.filter((file: LevelExportedFile) => file.previous === previous).length;
}

interface ILevelBuildResultViewProps extends BaseComponentProps {
  result: LevelBuildResult;
  /** Output path of the run, for the reveal action; the report's paths are display text. */
  outputPath: Nullable<string>;
  /** Game data of the form, passed to the spawn compiler only when a compile ran and read it. */
  gamedata: Nullable<string>;
}

/**
 * Result of a level build: written files with their size and what they replaced, removed files, geometry counts and
 * refused parts.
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
      // Files of an earlier build that this forced build removed.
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
        isStopped={true}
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
      isStopped={isCompileStopped}
      stats={stats}
      actions={
        <>
          <RevealPathButton tool={EToolId.XRAY_LEVEL_COMPILER} path={outputPath} label={"Show level"} />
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
