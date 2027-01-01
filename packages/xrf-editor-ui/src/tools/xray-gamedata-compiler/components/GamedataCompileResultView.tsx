import { formatCount } from "@xrf/format";
import { AssetTally, GamedataCompileResult } from "@xrf/ipc/types/xray-asset-pipeline";
import { GamedataCompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Nullable } from "@xrf/types";
import { CommandResult, ICommandResultStat } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { GamedataFindings } from "@/core/gamedata/components/GamedataFindings";
import { sumAssetTallies } from "@/core/gamedata/lib/asset-rules";
import { fromAssetFindings, fromPaths, IGamedataFinding } from "@/core/gamedata/lib/gamedata-finding";
import { getRayTraceStats, hasRayTraceFallback, IRayTraceUse } from "@/core/level/lib/compiler/ray-trace-use";
import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";
import {
  countCompileFindings,
  listCompileRayTraceUses,
} from "@/tools/xray-gamedata-compiler/lib/describe-gamedata-compile-outcome";

interface IGamedataCompileResultViewProps extends BaseComponentProps {
  result: GamedataCompileSummary;
  /** Gamedata directory the run wrote, for the reveal action. */
  outputPath: Nullable<string>;
}

/**
 * Result of a gamedata compile, with the files that need attention: refused, incomplete, stale and orphaned files, and
 * replaced game spawns.
 */
export function GamedataCompileResultView({
  "data-testid": dataTestId = "gamedata-compile-result",
  id,
  className,
  result,
  outputPath,
}: IGamedataCompileResultViewProps): ReactElement {
  const compiled: Nullable<GamedataCompileResult> = result.result;

  const uses: Array<IRayTraceUse> = useMemo(() => (compiled ? listCompileRayTraceUses(compiled) : []), [compiled]);

  const stats: Array<ICommandResultStat> = useMemo(() => {
    if (!compiled) {
      return [];
    }

    const totals: AssetTally = sumAssetTallies(compiled.rules);

    return [
      { label: "written", value: formatCount(totals.written) },
      { label: "unchanged", value: formatCount(totals.unchanged) },
      { label: "up to date", value: formatCount(totals.current) },
      { label: "stale", value: formatCount(compiled.stale.length) },
      { label: "refused", value: formatCount(compiled.refused.length) },
      { label: "incomplete", value: formatCount(compiled.incomplete.length) },
      { label: "orphans", value: formatCount(compiled.orphans.length) },
      { label: "deleted", value: formatCount(compiled.removed.length) },
      ...getRayTraceStats(uses),
    ];
  }, [compiled, uses]);

  const findings: Array<IGamedataFinding> = useMemo(
    () =>
      compiled
        ? [
            ...fromAssetFindings("refused", compiled.refused),
            ...fromAssetFindings("incomplete", compiled.incomplete),
            ...fromAssetFindings("stale", compiled.stale),
            ...fromPaths(
              "spawn replaced",
              "A game saved with the spawn before it does not load with it",
              compiled.replacedSpawns
            ),
            ...fromPaths("orphan", "No file of the rawdata gives it; Clean deletes it", compiled.orphans),
            ...fromPaths("deleted", "No file of the rawdata gave it", compiled.removed),
          ]
        : [],
    [compiled]
  );

  if (!compiled) {
    return (
      <CommandResult
        data-testid={dataTestId}
        id={id}
        className={className}
        headline={"Stopped before writing; the gamedata is as it was"}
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
      headline={`Compiled into ${outputPath ?? "the gamedata"}`}
      tone={
        countCompileFindings(compiled) > 0 || compiled.replacedSpawns.length > 0 || hasRayTraceFallback(uses)
          ? "warning"
          : "success"
      }
      isStopped={false}
      stats={stats}
      actions={<RevealPathButton tool={EToolId.XRAY_GAMEDATA_COMPILER} path={outputPath} label={"Show gamedata"} />}
    >
      <GamedataFindings findings={findings} emptyLabel={"The gamedata is the rawdata's whole build."} />
    </CommandResult>
  );
}
