import { formatCount } from "@xrf/format";
import { AssetTally, GamedataDecompileResult } from "@xrf/ipc/types/xray-asset-pipeline";
import { GamedataDecompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Nullable } from "@xrf/types";
import { CommandResult, ICommandResultStat } from "@xrf/ui/command-result";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useMemo } from "react";

import { GamedataFindings } from "@/core/gamedata/components/GamedataFindings";
import { sumAssetTallies } from "@/core/gamedata/lib/asset-rules";
import { fromAssetFindings, fromPaths, IGamedataFinding } from "@/core/gamedata/lib/gamedata-finding";
import { EToolId } from "@/core/routing/tool";
import { RevealPathButton } from "@/core/ui/reveal/RevealPathButton";
import { countDecompileFindings } from "@/tools/xray-gamedata-decompiler/lib/describe-gamedata-decompile-outcome";

interface IGamedataDecompileResultViewProps extends BaseComponentProps {
  result: GamedataDecompileSummary;
  /** Rawdata directory the run wrote, for the reveal action. */
  outputPath: Nullable<string>;
}

/**
 * Result of a gamedata decompile, with the files that need attention: refused, incomplete and unconverted files, files
 * left by an earlier decompile, and files edited since one.
 */
export function GamedataDecompileResultView({
  "data-testid": dataTestId = "gamedata-decompile-result",
  id,
  className,
  result,
  outputPath,
}: IGamedataDecompileResultViewProps): ReactElement {
  const decompiled: Nullable<GamedataDecompileResult> = result.result;

  const stats: Array<ICommandResultStat> = useMemo(() => {
    if (!decompiled) {
      return [];
    }

    const totals: AssetTally = sumAssetTallies(decompiled.rules);

    return [
      { label: "written", value: formatCount(totals.written) },
      { label: "unchanged", value: formatCount(totals.unchanged) },
      { label: "excluded", value: formatCount(decompiled.excluded) },
      { label: "kept as is", value: formatCount(decompiled.unconverted.length) },
      { label: "incomplete", value: formatCount(decompiled.incomplete.length) },
      { label: "refused", value: formatCount(decompiled.refused.length) },
      { label: "orphans", value: formatCount(decompiled.orphans.length) },
      { label: "edited", value: formatCount(decompiled.edited.length) },
    ];
  }, [decompiled]);

  const findings: Array<IGamedataFinding> = useMemo(
    () =>
      decompiled
        ? [
            ...fromAssetFindings("refused", decompiled.refused),
            ...fromAssetFindings("incomplete", decompiled.incomplete),
            ...fromPaths(
              "orphan",
              "An earlier decompile wrote it; the gamedata no longer gives it",
              decompiled.orphans
            ),
            ...fromAssetFindings("kept as is", decompiled.unconverted),
            ...fromPaths("edited", "Changed since it was decompiled, so left as it is", decompiled.edited),
          ]
        : [],
    [decompiled]
  );

  if (!decompiled) {
    return (
      <CommandResult
        data-testid={dataTestId}
        id={id}
        className={className}
        headline={"Stopped before writing; the rawdata is as it was"}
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
      headline={`Decompiled into ${outputPath ?? "the rawdata"}`}
      tone={countDecompileFindings(decompiled) > 0 ? "warning" : "success"}
      isStopped={false}
      stats={stats}
      actions={<RevealPathButton tool={EToolId.XRAY_GAMEDATA_DECOMPILER} path={outputPath} label={"Show rawdata"} />}
    >
      <GamedataFindings
        findings={findings}
        emptyLabel={"The rawdata holds every file of the gamedata as its source."}
      />
    </CommandResult>
  );
}
