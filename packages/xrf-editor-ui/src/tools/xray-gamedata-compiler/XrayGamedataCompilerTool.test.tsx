import { beforeEach, describe, expect, it } from "@jest/globals";
import { fireEvent, waitFor } from "@testing-library/react";
import { EXrayGamedataCommand } from "@xrf/ipc/commands/xray-gamedata";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { GamedataProfile, GamedataSurvey } from "@xrf/ipc/types/xray-asset-pipeline";
import { GamedataCompileRequest, GamedataCompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Nullable } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";
import { clearLocalStorage, getFieldValueStorageKey, setLocalStorageValue } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";
import { GamedataCompilerService } from "@/tools/xray-gamedata-compiler/services/gamedata-compiler.service";

import { XrayGamedataCompilerTool } from "./XrayGamedataCompilerTool";

function survey(profile: Nullable<GamedataProfile>): GamedataSurvey {
  return {
    profile,
    kinds: {
      kept: { current: 3, stale: 0, unbuilt: 0, firstStale: null },
      level: {
        current: 0,
        stale: 1,
        unbuilt: 0,
        firstStale: { path: "levels\\l01", reason: "levels/l01.level changed" },
      },
    },
    levels: {
      l01: {
        current: 0,
        stale: 1,
        unbuilt: 0,
        firstStale: { path: "levels\\l01", reason: "levels/l01.level changed" },
      },
    },
    refused: [],
    orphans: ["sounds\\notes"],
  };
}

const COMPILED: GamedataCompileSummary = {
  outcome: "completed",
  result: {
    rules: { level: { written: 1, unchanged: 0, current: 0 }, kept: { written: 0, unchanged: 0, current: 3 } },
    refused: [],
    incomplete: [],
    orphans: ["sounds\\notes"],
    removed: [],
    stale: [],
    replacedSpawns: [],
    timings: { rules: {}, levelParts: [] },
  },
};

function render() {
  return renderWithProviders(<XrayGamedataCompilerTool />, {
    route: "/xray-gamedata-compiler",
    bindings: [GamedataCompilerService],
  });
}

describe("XrayGamedataCompilerTool", () => {
  beforeEach(() => {
    clearLocalStorage();
    setLocalStorageValue(getFieldValueStorageKey(EToolId.XRAY_GAMEDATA_COMPILER, "rawdata"), "D:\\qa\\rawdata");
    setLocalStorageValue(getFieldValueStorageKey(EToolId.XRAY_GAMEDATA_COMPILER, "gamedata"), "D:\\qa\\gamedata");
  });

  it("shows how each kind and level stands, compiles the level ticked, and shows what it wrote", async () => {
    let sent: Nullable<GamedataCompileRequest> = null;

    mockIpcCommands({
      [EXrayGamedataCommand.SURVEY]: survey("dev"),
      [EXrayGamedataCommand.COMPILE]: ({ request }) => {
        sent = request;

        return COMPILED;
      },
    });

    const { findByRole, getByRole, getByText, findByText } = render();

    fireEvent.click(await findByRole("checkbox", { name: "l01" }));

    expect(getByText("3 file(s), up to date")).toBeInTheDocument();
    expect(getByText("Delete the 1 file(s) of the gamedata no file of the rawdata gives")).toBeInTheDocument();

    const submit = getByRole("button", { name: "Compile chosen" });

    await waitFor(() => expect(submit).toBeEnabled());
    fireEvent.click(submit);

    expect(await findByText("Compiled into D:\\qa\\gamedata")).toBeInTheDocument();
    expect(sent).toEqual({
      rawdata: "D:\\qa\\rawdata",
      gamedata: "D:\\qa\\gamedata",
      profile: "dev",
      targets: { rules: [], levels: ["l01"] },
      isClean: false,
    });
  });

  it("compiles a gamedata with the profile it was compiled with, whatever was chosen for a new one", async () => {
    let sent: Nullable<GamedataCompileRequest> = null;

    setLocalStorageValue(getFieldValueStorageKey(EToolId.XRAY_GAMEDATA_COMPILER, "profile"), "dev");
    mockIpcCommands({
      [EXrayGamedataCommand.SURVEY]: survey("release"),
      [EXrayGamedataCommand.COMPILE]: ({ request }) => {
        sent = request;

        return COMPILED;
      },
    });

    const { findByText, getByRole } = render();

    expect(
      await findByText(
        "This gamedata was compiled with the release profile, which it keeps; compile another into a new directory"
      )
    ).toBeInTheDocument();

    const submit = getByRole("button", { name: "Compile everything" });

    await waitFor(() => expect(submit).toBeEnabled());
    fireEvent.click(submit);

    await findByText("Compiled into D:\\qa\\gamedata");
    expect(sent).toMatchObject({ profile: "release", targets: { rules: [], levels: [] } });
  });
});
