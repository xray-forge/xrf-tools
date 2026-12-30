import { LevelCompileReport, LevelCompileStepReport } from "@xrf/ipc/types/xray-level-compiler";
import { LevelBuildReport } from "@xrf/ipc/types/xray-level-rawdata";
import { Nullable } from "@xrf/types";

/**
 * Describes a build's result in one sentence: what was built, where, and what the compile ran or that it was stopped.
 *
 * @param report - Report of the build.
 * @param compile - Report of the compile, or null when none finished.
 * @param isCompileStopped - Whether the run was cancelled after the build was written.
 */
export function describeBuildHeadline(
  report: LevelBuildReport,
  compile: Nullable<LevelCompileReport>,
  isCompileStopped: boolean
): string {
  const built: string = `Built ${report.source} into ${report.destination}`;

  if (isCompileStopped) {
    return `${built}; the compile was stopped, and what it wrote so far stays`;
  }

  if (compile && compile.steps.length > 0) {
    return `${built} and compiled it: ${compile.steps.map((step: LevelCompileStepReport) => step.step).join(", ")}`;
  }

  return built;
}
