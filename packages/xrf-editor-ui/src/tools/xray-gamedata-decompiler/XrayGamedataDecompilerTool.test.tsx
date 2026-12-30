import { beforeEach, describe, expect, it } from "@jest/globals";
import { fireEvent, waitFor } from "@testing-library/react";
import { EXrayGamedataCommand } from "@xrf/ipc/commands/xray-gamedata";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { GamedataDecompileRequest, GamedataDecompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Nullable } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";
import { clearLocalStorage, getFieldValueStorageKey, setLocalStorageValue } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";
import { GamedataDecompilerService } from "@/tools/xray-gamedata-decompiler/services/gamedata-decompiler.service";

import { XrayGamedataDecompilerTool } from "./XrayGamedataDecompilerTool";

const DECOMPILED: GamedataDecompileSummary = {
  outcome: "completed",
  result: {
    rules: { kept: { written: 2, unchanged: 0, current: 0 } },
    excluded: 0,
    unconverted: [],
    incomplete: [],
    edited: [],
    refused: [{ path: "meshes\\broken.ogf", reason: "no object gives it back" }],
    orphans: [],
  },
};

describe("XrayGamedataDecompilerTool", () => {
  beforeEach(() => {
    clearLocalStorage();
    setLocalStorageValue(getFieldValueStorageKey(EToolId.XRAY_GAMEDATA_DECOMPILER, "gamedata"), "D:\\qa\\gamedata");
    setLocalStorageValue(getFieldValueStorageKey(EToolId.XRAY_GAMEDATA_DECOMPILER, "rawdata"), "D:\\qa\\rawdata");
  });

  it("decompiles the gamedata into the rawdata and lists what it refused", async () => {
    let sent: Nullable<GamedataDecompileRequest> = null;

    mockIpcCommands({
      [EXrayGamedataCommand.DECOMPILE]: ({ request }) => {
        sent = request;

        return DECOMPILED;
      },
    });

    const { getByRole, findByText } = renderWithProviders(<XrayGamedataDecompilerTool />, {
      route: "/xray-gamedata-decompiler",
      bindings: [GamedataDecompilerService],
    });

    const submit = getByRole("button", { name: "Decompile" });

    await waitFor(() => expect(submit).toBeEnabled());
    fireEvent.click(submit);

    expect(await findByText("Decompiled into D:\\qa\\rawdata")).toBeInTheDocument();
    expect(await findByText("meshes\\broken.ogf")).toBeInTheDocument();
    expect(sent).toEqual({ gamedata: "D:\\qa\\gamedata", rawdata: "D:\\qa\\rawdata" });
  });
});
