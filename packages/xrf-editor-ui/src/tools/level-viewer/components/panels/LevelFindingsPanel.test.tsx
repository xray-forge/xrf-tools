import { describe, expect, it } from "@jest/globals";
import { RenderResult, waitFor, within } from "@testing-library/react";
import { AsyncState } from "@xrf/async";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { EXrayEngineChoice } from "@xrf/ipc/types/xrf-engine-target";
import { ERenderTextureGroup, RenderLoadFailure } from "@xrf/ipc/types/xrf-renderer-contract";

import { mockLevelViewContainer } from "@/core/level/fixtures/level-container";
import {
  mockLevelObject,
  mockLevelPartResponses,
  mockLevelTextureReference,
  mockSectorOutline,
  mockSelectedLevelDescription,
} from "@/core/level/fixtures/level.mocks";
import { ILevelResident } from "@/core/level/lib/render/level-resident";
import { EMPTY_LEVEL_TEXTURE_REPORT } from "@/core/level/lib/texture/level-texture-report";
import { mockCommandAnswer } from "@/core/operations/fixtures/command-operation.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { renderWithProviders } from "@/fixtures/utils/render";

import { LevelFindingsPanel } from "./LevelFindingsPanel";

interface IRenderFindingsOptions {
  isPresent: boolean;
  unreadable?: RenderLoadFailure;
  resident?: AsyncState<ILevelResident>;
}

async function renderFindings({ isPresent, unreadable, resident }: IRenderFindingsOptions): Promise<RenderResult> {
  const level = mockSelectedLevelDescription({ sectors: [mockSectorOutline({ sector: 0 })] });

  mockIpcCommands({
    [ELevelsCommand.OPEN_LEVEL]: mockSessionResponse(level),
    ...mockLevelPartResponses({ textures: [mockLevelTextureReference("stone", isPresent)] }),
    [ELevelsCommand.DESCRIBE_OBJECTS]: mockSessionResponse(
      unreadable ? { objects: [mockLevelObject()], visuals: [unreadable.name] } : { objects: [], visuals: [] }
    ),
  });

  const { container, load: service, residency } = mockLevelViewContainer();

  await service.open({
    source: { kind: "asset", logicalPath: "levels\\zaton" },
    roots: level.roots,
    isDltx: false,
    engine: EXrayEngineChoice.VANILLA,
  });
  // Waits for the spawn, which is listed after the level opens, so the panel renders once with both.
  await waitFor(() => expect(service.spawnReport.isListed).toBe(true));

  const answered: ILevelResident = {
    findings: { models: unreadable ? [unreadable] : [], sectors: [], skipped: [] },
    surfaces: new Map(),
    textures: isPresent
      ? EMPTY_LEVEL_TEXTURE_REPORT
      : {
          notResident: 0,
          residency: new Map(),
          findings: [
            {
              group: ERenderTextureGroup.SURFACES,
              reason: "Nothing in the mounted roots answers to 'stone'",
              reference: "stone",
            },
          ],
          uploaded: 0,
        },
  };

  mockCommandAnswer(residency.resident, resident ?? AsyncState.ready(answered));

  return renderWithProviders(<LevelFindingsPanel />, { container });
}

describe("LevelFindingsPanel", () => {
  it("says what was checked when a level read cleanly", async () => {
    const { getByTestId } = await renderFindings({ isPresent: true });

    expect(getByTestId("level-problems-panel").textContent).toContain(
      "its textures, shader entries, sectors' drawables and spawned visuals"
    );
  });

  // Nothing reported yet is not the same as nothing found.
  it("says the renderer's part is not read yet rather than calling the level clean", async () => {
    const { getByTestId } = await renderFindings({ isPresent: true, resident: AsyncState.idle() });
    const panel: HTMLElement = getByTestId("level-problems-panel");

    expect(getByTestId("editor-problems-status")).toHaveTextContent(
      "Not read yet: the renderer says what it could not draw once the level is resident."
    );
    expect(panel.textContent).not.toContain("No problems found");
  });

  it("says why the renderer's part could not be read", async () => {
    const { getByTestId } = await renderFindings({
      isPresent: true,
      resident: AsyncState.failed(new Error("The viewport is gone")),
    });

    expect(getByTestId("editor-problems-status")).toHaveTextContent(
      "Could not read what it could not draw: The viewport is gone."
    );
    expect(getByTestId("level-problems-panel").textContent).not.toContain("No problems found");
  });

  it("names a texture the roots answer nothing for", async () => {
    const { getByTestId } = await renderFindings({ isPresent: false });
    const panel: HTMLElement = getByTestId("level-problems-panel");

    expect(panel.textContent).toContain("stone");
    expect(panel.textContent).toContain("Nothing in the mounted roots");
  });

  it("names a spawned visual the backend could not read, whose objects are absent", async () => {
    const { getByTestId } = await renderFindings({
      isPresent: true,
      unreadable: { name: "physics\\box", reason: "Failed to read visual" },
    });
    const panel: HTMLElement = getByTestId("level-problems-panel");

    expect(within(panel).getByTitle("physics\\box")).toHaveTextContent("box");
    expect(panel.textContent).toContain("Its objects are not drawn: Failed to read visual");
  });

  it("stands empty until a level is open", () => {
    const { getByTestId } = renderWithProviders(<LevelFindingsPanel />, {
      container: mockLevelViewContainer().container,
    });

    expect(getByTestId("level-problems-panel").textContent).toContain("No level open");
  });
});
