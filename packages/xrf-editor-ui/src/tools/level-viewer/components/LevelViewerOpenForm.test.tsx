import { beforeEach, describe, expect, it } from "@jest/globals";
import { fireEvent, RenderResult } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container } from "@wirestate/core";
import { EAssetsCommand } from "@xrf/ipc/commands/assets";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { mockInvoke, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EXrayEngine, EXrayEngineEvidence, XrayEngineResolution } from "@xrf/ipc/types/xrf-engine-target";
import { LevelEntry } from "@xrf/ipc/types/xrf-level-source";

import { AssetService } from "@/core/assets/services";
import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { LevelLoadService } from "@/core/level/services/level-load";
import { clearLocalStorage } from "@/core/storage";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { LevelViewerListService } from "@/tools/level-viewer/services/level-viewer-list";

import { LevelViewerOpenForm } from "./LevelViewerOpenForm";

const INSTALLATION: string = "C:\\game";
const OTHER_INSTALLATION: string = "C:\\extended";

const EXTENDED_DETECTION: XrayEngineResolution = {
  engine: EXrayEngine.EXTENDED,
  evidence: EXrayEngineEvidence.EXTENDED_EXECUTABLES,
  subject: "C:\\extended\\AnomalyLauncher.exe",
};

function mockEntry(name: string): LevelEntry {
  return { hasGeometry: true, logicalPath: `levels\\${name}`, name };
}

function renderForm(): RenderResult {
  const container: Container = mockContainer([AssetService, LevelViewerListService, LevelLoadService]);

  return renderWithProviders(<LevelViewerOpenForm />, { route: "/level-viewer", container });
}

function setRoot(form: RenderResult, path: string): void {
  fireEvent.change(form.getByRole("textbox", { name: "Game root" }), { target: { value: path } });
}

describe("LevelViewerOpenForm", () => {
  beforeEach(() => {
    clearLocalStorage();
    resetMockInvoke();

    mockIpcCommands({ [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton"), mockEntry("jupiter")] });
  });

  it("lists what the root holds", async () => {
    const form: RenderResult = renderForm();

    setRoot(form, INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));

    expect(await form.findByRole("option", { name: "zaton" })).toBeInTheDocument();
    expect(form.getByRole("option", { name: "jupiter" })).toBeInTheDocument();
  });

  // Which level is opened is the one decision this form exists to take, and a preselected first entry is one that
  // gets submitted without being read.
  it("opens nothing until a level has been chosen", async () => {
    const form: RenderResult = renderForm();

    setRoot(form, INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));

    expect(await form.findByRole("button", { name: "Open" })).toBeDisabled();

    await userEvent.click(form.getByRole("option", { name: "zaton" }));

    expect(form.getByRole("button", { name: "Open" })).toBeEnabled();
  });

  // A listing belongs to the root it was made from: a level of that name under another root is another file.
  it("forgets the levels when the root changes", async () => {
    const form: RenderResult = renderForm();

    setRoot(form, INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));
    await userEvent.click(await form.findByRole("option", { name: "zaton" }));

    setRoot(form, OTHER_INSTALLATION);

    expect(form.queryByRole("option", { name: "zaton" })).not.toBeInTheDocument();
    expect(form.getByRole("button", { name: "List levels" })).toBeInTheDocument();
  });

  it("asks for the choice again once the new root has been listed", async () => {
    const form: RenderResult = renderForm();

    setRoot(form, INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));
    await userEvent.click(await form.findByRole("option", { name: "zaton" }));

    setRoot(form, OTHER_INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));

    expect(await form.findByRole("button", { name: "Open" })).toBeDisabled();
  });

  // The lights of a level are read from the game's configs, which resolve as the dialect the person chose says.
  it("opens the level with the configs dialect chosen", async () => {
    mockIpcCommands({
      [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton")],
      [ELevelsCommand.OPEN_LEVEL]: mockSessionResponse(mockSelectedLevelDescription()),
    });

    const form: RenderResult = renderForm();

    setRoot(form, INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));
    await userEvent.click(await form.findByRole("option", { name: "zaton" }));
    await userEvent.click(form.getByRole("button", { name: "DLTX" }));
    await userEvent.click(form.getByRole("button", { name: "Open" }));

    const opened: ReadonlyArray<unknown> | undefined = mockInvoke.mock.calls.find(
      ([name]: ReadonlyArray<unknown>) => name === ELevelsCommand.OPEN_LEVEL
    );

    expect(opened?.[1]).toMatchObject({
      request: { engine: "auto", isDltx: true, source: { kind: "asset", logicalPath: "levels\\zaton" } },
    });
  });

  it("says what Auto reads the listed root as, and why", async () => {
    mockIpcCommands({
      [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton")],
      [EAssetsCommand.DETECT_ENGINE]: EXTENDED_DETECTION,
    });

    const form: RenderResult = renderForm();

    setRoot(form, OTHER_INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));

    const auto: HTMLElement = await form.findByRole("button", {
      name: "Auto: Extended (extended engine executables found)",
    });

    expect(auto).toHaveAttribute("aria-pressed", "true");
    expect(mockInvoke).toHaveBeenCalledWith(EAssetsCommand.DETECT_ENGINE, {
      roots: { asset: null, roots: [{ mode: "auto", path: OTHER_INSTALLATION }] },
    });
  });

  // An override is a fact about one game: the next time that root is listed it is still read the way it was told.
  it("opens with an override and remembers it for that root alone", async () => {
    mockIpcCommands({
      [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton")],
      [ELevelsCommand.OPEN_LEVEL]: mockSessionResponse(mockSelectedLevelDescription()),
      [EAssetsCommand.DETECT_ENGINE]: EXTENDED_DETECTION,
    });

    const form: RenderResult = renderForm();

    setRoot(form, OTHER_INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));
    await userEvent.click(await form.findByRole("option", { name: "zaton" }));
    await userEvent.click(form.getByRole("button", { name: "Vanilla" }));
    await userEvent.click(form.getByRole("button", { name: "Open" }));

    const opened: ReadonlyArray<unknown> | undefined = mockInvoke.mock.calls.find(
      ([name]: ReadonlyArray<unknown>) => name === ELevelsCommand.OPEN_LEVEL
    );

    expect(opened?.[1]).toMatchObject({ request: { engine: "vanilla" } });

    form.unmount();

    const again: RenderResult = renderForm();

    setRoot(again, OTHER_INSTALLATION);
    await userEvent.click(again.getByRole("button", { name: "List levels" }));

    expect(await again.findByRole("button", { name: "Vanilla" })).toHaveAttribute("aria-pressed", "true");

    setRoot(again, INSTALLATION);
    await userEvent.click(again.getByRole("button", { name: "List levels" }));

    expect(await again.findByRole("button", { name: /^Auto/ })).toHaveAttribute("aria-pressed", "true");
  });

  it("leaves a failed listing on its own button to retry", async () => {
    mockIpcCommands({
      [ELevelsCommand.LIST_LEVELS]: () => {
        throw new Error("no roots are mounted");
      },
    });

    const form: RenderResult = renderForm();

    setRoot(form, INSTALLATION);
    await userEvent.click(form.getByRole("button", { name: "List levels" }));

    expect(await form.findByText("no roots are mounted")).toBeInTheDocument();
    expect(form.getByRole("button", { name: "List levels" })).toBeInTheDocument();
  });
});
