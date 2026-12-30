import { formatCount } from "@xrf/format";
import { LevelDecompileReport } from "@xrf/ipc/types/xray-level-rawdata";
import { LevelDecompileResult } from "@xrf/ipc/types/xrf-editor-levels";
import { Nullable } from "@xrf/types";
import { CommandResult, ICommandResultStat } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { LevelSceneFindings } from "@/core/level/components/findings/LevelSceneFindings";
import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";

import { LevelDecompileEditorAction } from "./LevelDecompileEditorAction";

interface ILevelDecompileResultViewProps extends BaseComponentProps {
  result: LevelDecompileResult;
  /** Scene path of the run, to reveal and open it; the report's paths are display text. */
  outputPath: Nullable<string>;
  /** Objects root that the run wrote the level's objects into, or null for `objects` beside the scene's directory. */
  objects: Nullable<string>;
  /** Libraries that the run placed objects from. */
  libraries: ReadonlyArray<string>;
}

/**
 * Result of a level decompile: the scene's tools, static geometry counts and the pieces the scene could not hold, with
 * an action that opens the scene in the level editor.
 */
export function LevelDecompileResultView({
  "data-testid": dataTestId = "level-decompile-result",
  id,
  className,
  result,
  outputPath,
  objects,
  libraries,
}: ILevelDecompileResultViewProps): ReactElement {
  const report: Nullable<LevelDecompileReport> = result.report;

  const stats: Array<ICommandResultStat> = useMemo(() => {
    if (!report) {
      return [];
    }

    return [
      { label: "tools", value: report.tools.length },
      { label: "objects", value: formatCount(report.geometry?.objects ?? 0) },
      { label: "faces", value: formatCount(report.geometry?.faces ?? 0) },
      { label: "tree models", value: formatCount(report.geometry?.treeModels ?? 0) },
      {
        label: "library objects",
        value: formatCount((report.geometry?.instances ?? 0) + (report.geometry?.libraryTreeModels ?? 0)),
      },
      { label: "textures", value: report.textures },
      { label: "inferred", value: report.inferred.length },
      { label: "left out", value: report.findings.length },
      // Parts and objects of an earlier decompile that this forced one removed.
      { label: "removed", value: report.removed.length },
    ];
  }, [report]);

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
      headline={`Decompiled ${report.source} into ${report.destination}`}
      tone={report.findings.length > 0 ? "warning" : "success"}
      isStopped={false}
      stats={stats}
      actions={
        <>
          <RevealPathButton tool={EToolId.XRAY_LEVEL_DECOMPILER} path={outputPath} label={"Show scene"} />
          <LevelDecompileEditorAction scene={outputPath} objects={objects} libraries={libraries} />
        </>
      }
    >
      <LevelSceneFindings findings={report.findings} emptyLabel={"The scene holds everything the level did."} />
    </CommandResult>
  );
}
