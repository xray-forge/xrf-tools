import { BuildInfo } from "@xrf/ipc/types/xrf-build-info";

import { getCommitUrl, getWorkflowRunUrl } from "@/core/configs";

import { IAboutRow, statedRows } from "./about-row";

/**
 * Describes the running build.
 *
 * @param build - Build the backend reported.
 * @returns Rows for the known facts, in display order.
 */
export function describeBuild(build: BuildInfo): Array<IAboutRow> {
  return statedRows([
    ["Version", `${build.version} (${build.kind})`],
    [
      "Commit",
      build.commit ? `${build.commit.slice(0, 7)}${build.isDirty ? " (dirty)" : ""}` : null,
      build.commit ? getCommitUrl(build.commit) : undefined,
    ],
    ["Branch", build.reference],
    ["Built", build.builtAt],
    ["Target", build.target],
    ["Compiler", build.rustc],
    ["Optimization", build.optimization],
    ["Workflow", build.runId, build.runId ? getWorkflowRunUrl(build.runId) : undefined],
  ]);
}
