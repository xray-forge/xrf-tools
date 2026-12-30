import { beforeEach, describe, expect, it } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";
import { LevelCompileReport } from "@xrf/ipc/types/xray-level-compiler";
import { LevelBuildResult } from "@xrf/ipc/types/xrf-editor-levels";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";
import { ESpawnCompilerField } from "@/core/spawn/lib/compiler/spawn-compiler-field";
import { clearLocalStorage, getFieldValueStorageKey, getLocalStorageValue, setLocalStorageValue } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";

import { LevelBuildResultView } from "./LevelBuildResultView";

const LEVEL: string = "D:\\qa\\gamedata\\levels\\zaton";
const GAMEDATA_KEY: string = getFieldValueStorageKey(EToolId.XRAY_SPAWN_COMPILER, ESpawnCompilerField.GAMEDATA);

function result(compile: Nullable<LevelCompileReport>): LevelBuildResult {
  return {
    outcome: EJobOutcome.COMPLETED,
    report: { source: "D:\\qa\\zaton.level", destination: LEVEL, files: [], removed: [], geometry: null, findings: [] },
    compile,
  };
}

describe("LevelBuildResultView", () => {
  beforeEach(() => {
    clearLocalStorage();
    setLocalStorageValue(GAMEDATA_KEY, "D:\\remembered");
  });

  it("hands the spawn compiler the game data a compile of this run read", async () => {
    const { getByRole } = renderWithProviders(
      <LevelBuildResultView
        result={result({ level: LEVEL, steps: [] })}
        outputPath={LEVEL}
        gamedata={"C:\\Games\\CoP\\gamedata"}
      />,
      { route: "/xray-level-compiler" }
    );

    await userEvent.click(getByRole("button", { name: "Build spawn" }));

    expect(getLocalStorageValue(GAMEDATA_KEY)).toBe("C:\\Games\\CoP\\gamedata");
  });

  it("names the GPU that traced the compile's rays", () => {
    const { getByText } = renderWithProviders(
      <LevelBuildResultView
        result={result({
          level: LEVEL,
          steps: [
            {
              step: "details",
              duration: 5,
              run: {
                kind: "detailLighter",
                slots: { unplanted: 0, emptied: 0, untouched: 0, lit: 1 },
                tracedOn: { kind: "gpu", name: "A GPU (Vulkan)" },
              },
              phases: [],
            },
          ],
        })}
        outputPath={LEVEL}
        gamedata={null}
      />,
      { route: "/xray-level-compiler" }
    );

    expect(getByText("A GPU (Vulkan)")).toBeInTheDocument();
    expect(getByText("traced rays")).toBeInTheDocument();
  });

  // The form remembers game data from earlier runs, but a build without a compile does not read it.
  it("hands no game data for a build that ran no compile", async () => {
    const { getByRole } = renderWithProviders(
      <LevelBuildResultView result={result(null)} outputPath={LEVEL} gamedata={"C:\\Games\\Other\\gamedata"} />,
      { route: "/xray-level-compiler" }
    );

    await userEvent.click(getByRole("button", { name: "Build spawn" }));

    expect(getLocalStorageValue(GAMEDATA_KEY)).toBe("D:\\remembered");
  });
});
