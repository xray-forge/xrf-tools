import { useInjection } from "@wirestate/react";
import { GamedataDecompileRequest } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { ReactElement, useCallback, useMemo } from "react";

import { EToolId } from "@/core/routing/tool";
import { JobPickerForm } from "@/core/shell/chrome/JobPickerForm";
import { IPathField, PathFormRow, usePathField } from "@/core/ui/form";
import { GamedataDecompilerService } from "@/tools/xray-gamedata-decompiler/services/gamedata-decompiler.service";

import { GamedataDecompileResultView } from "./components/GamedataDecompileResultView";

export function XrayGamedataDecompilerTool(): ReactElement {
  const log: Logger = useLogger(__MODULE_NAME__);

  const decompilerService: GamedataDecompilerService = useInjection(GamedataDecompilerService);

  const isRunning: boolean = decompilerService.operation.isRunning;

  const gamedata: IPathField = usePathField({
    tool: EToolId.XRAY_GAMEDATA_DECOMPILER,
    id: "gamedata",
    title: "Select gamedata directory",
    isDirectory: true,
    isDisabled: isRunning,
  });

  const rawdata: IPathField = usePathField({
    tool: EToolId.XRAY_GAMEDATA_DECOMPILER,
    id: "rawdata",
    title: "Select rawdata directory to write",
    isDirectory: true,
    isSave: true,
    isDisabled: isRunning,
  });

  const gamedataPath: Nullable<string> = gamedata.value;
  const rawdataPath: Nullable<string> = rawdata.value;

  const request: Nullable<GamedataDecompileRequest> = useMemo(
    () => (gamedataPath && rawdataPath ? { gamedata: gamedataPath, rawdata: rawdataPath } : null),
    [gamedataPath, rawdataPath]
  );

  const onDecompile = useCallback(
    async (submitted: GamedataDecompileRequest) => {
      log.info("Decompiling gamedata:", submitted.gamedata);

      await decompilerService.decompile(submitted);
    },
    [decompilerService, log]
  );

  return (
    <JobPickerForm
      operation={decompilerService.operation}
      request={request}
      isSubmitDisabled={!gamedata.isValid || !rawdata.isValid}
      title={"Decompile a gamedata"}
      description={
        "Writes a whole gamedata back as the rawdata it is built from: objects, particle and spawn directories, " +
        "level scenes, and every other file as it is."
      }
      submitLabel={"Decompile"}
      renderResult={(result) => <GamedataDecompileResultView result={result} outputPath={rawdataPath} />}
      onSubmit={onDecompile}
    >
      <PathFormRow
        isDisabled={isRunning}
        label={"Gamedata"}
        description={"Directory holding configs, meshes, levels and the rest"}
        field={gamedata}
      />

      <PathFormRow
        isDisabled={isRunning}
        label={"Rawdata"}
        description={"The tree to write: a new directory, or one an earlier decompile wrote"}
        field={rawdata}
      />
    </JobPickerForm>
  );
}
