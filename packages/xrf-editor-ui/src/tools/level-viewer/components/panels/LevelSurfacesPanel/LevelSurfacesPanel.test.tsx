import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, RenderResult, waitFor, within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container, EventBus } from "@wirestate/core";
import { AsyncState } from "@xrf/async";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { SESSION_CHANGE_EVENT } from "@xrf/ipc/session";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { SessionChange } from "@xrf/ipc/types/xrf-editor-core";
import { LEVEL_SURFACES_PART } from "@xrf/ipc/types/xrf-level-source";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { Nullable } from "@xrf/types";

import { mockLevelRenderBindings } from "@/core/level/fixtures/level-render";
import {
  mockLevelPartAnswer,
  mockLevelPartResponses,
  mockLevelTextureReport,
  mockSelectedLevelDescription,
} from "@/core/level/fixtures/level.mocks";
import { ELevelPick } from "@/core/level/lib/pick/level-pick";
import { EMPTY_LEVEL_RESIDENT } from "@/core/level/lib/render/level-resident";
import { ILevelTextureReport } from "@/core/level/lib/texture/level-texture-report";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { mockCommandAnswer } from "@/core/operations/fixtures/command-operation.mocks";
import { mockSurfaceDescriptor } from "@/core/visuals/fixtures/visual.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";

import { LevelSurfacesPanel } from "./LevelSurfacesPanel";

const TABLE: Array<XraySurfaceDescriptor> = [
  mockSurfaceDescriptor({ shader: "default", textures: ["wall\\wall_panel"] }),
  mockSurfaceDescriptor({ shader: null, declaration: { kind: "undeclared" }, textures: [] }),
  mockSurfaceDescriptor({
    declaration: {
      function: "normal",
      program: "wmark",
      isAlphaTested: true,
      isBlended: true,
      isDepthWritten: false,
      isWallmark: true,
      kind: "scripted",
      script: "shaders\\r2\\effects_wallmarkmult.s",
    },
    draw: { isDoubled: true, kind: "multiplied" },
    shader: "effects\\wallmarkmult",
    textures: ["decal\\decal_poteki"],
  }),
  // A level names the same shader once per decal texture.
  mockSurfaceDescriptor({
    declaration: {
      function: "normal",
      program: "wmark",
      isAlphaTested: true,
      isBlended: true,
      isDepthWritten: false,
      isWallmark: true,
      kind: "scripted",
      script: "shaders\\r2\\effects_wallmarkmult.s",
    },
    draw: { isDoubled: true, kind: "multiplied" },
    shader: "effects\\wallmarkmult",
    textures: ["decal\\decal_rza_a"],
  }),
];

async function renderPanel(
  textures?: ILevelTextureReport,
  arrange?: (container: Container) => void
): Promise<RenderResult> {
  mockIpcCommands({
    [ELevelsCommand.RESTORE_LEVEL]: mockSessionResponse(mockSelectedLevelDescription()),
    ...mockLevelPartResponses({ surfaces: TABLE }),
  });

  const container: Container = mockContainer([...mockLevelRenderBindings()]);
  const service: LevelLoadService = container.get(LevelLoadService);

  if (textures) {
    mockCommandAnswer(
      container.get(LevelResidencyService).resident,
      AsyncState.ready({ ...EMPTY_LEVEL_RESIDENT, textures })
    );
  }

  arrange?.(container);

  const result: RenderResult = renderWithProviders(<LevelSurfacesPanel />, { container, route: "/level-viewer" });

  // Mounting provisions the container, which restores the backend's level.
  await waitFor(() => expect(service.selection.isRestored).toBe(true));

  return result;
}

async function choose(view: RenderResult, filter: string, label: string): Promise<HTMLElement> {
  await userEvent.click(view.getByRole("textbox", { name: "Filter surfaces" }));
  await userEvent.paste(filter);
  await userEvent.click(await view.findByText(label));

  return view.findByTestId("level-surface-details");
}

function listRows(view: RenderResult): Array<string> {
  return within(view.getByRole("tree", { name: "Shader table" }))
    .getAllByRole("treeitem")
    .map((it: HTMLElement) => it.textContent ?? "");
}

describe("LevelSurfacesPanel", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("says nothing is open before a level is", () => {
    const container: Container = mockContainer([...mockLevelRenderBindings()]);
    const { getByText } = renderWithProviders(<LevelSurfacesPanel />, { container, route: "/level-viewer" });

    expect(getByText("No level open. Open one to see how its surfaces are drawn.")).toBeInTheDocument();
  });

  // Entries without a shader keep their index in the table but are not listed.
  it("groups the entries naming a shader by it, counting each shader's", async () => {
    const view: RenderResult = await renderPanel();

    expect(listRows(view)).toEqual(["default1", "effects\\wallmarkmult2"]);
    expect(view.getByText("3")).toBeInTheDocument();
    expect(view.queryByText(/\(no shader\)/)).not.toBeInTheDocument();
  });

  it("opens what a filter matches, each entry by its id and texture with what it is drawn as", async () => {
    const view: RenderResult = await renderPanel();

    await userEvent.click(view.getByRole("textbox", { name: "Filter surfaces" }));

    await userEvent.paste("decal");

    await waitFor(() =>
      expect(listRows(view)).toEqual([
        "effects\\wallmarkmult2",
        "2 · decal\\decal_potekiMultiplied 2x",
        "3 · decal\\decal_rza_aMultiplied 2x",
      ])
    );
  });

  it("says what a chosen entry was read from and what it is drawn as", async () => {
    const view: RenderResult = await renderPanel();
    const details: HTMLElement = await choose(view, "poteki", "2 · decal\\decal_poteki");

    expect(details).toHaveTextContent("2 · effects\\wallmarkmult · decal\\decal_poteki");
    expect(within(details).getByText(/shaders\\r2\\effects_wallmarkmult\.s, function 'normal'/)).toBeInTheDocument();
    expect(within(details).getByText("Multiplied 2x")).toBeInTheDocument();
  });

  it("says which pass of the frame draws the entry", async () => {
    const view: RenderResult = await renderPanel();
    const details: HTMLElement = await choose(view, "poteki", "2 · decal\\decal_poteki");

    expect(within(details).getByText("the albedo, before any light reaches it")).toBeInTheDocument();
  });

  it("says when a checker stands in for what the entry dresses with", async () => {
    const view: RenderResult = await renderPanel(
      mockLevelTextureReport({
        ["decal\\decal_poteki"]: { reason: "Nothing in the mounted roots answers to it", upload: null },
      })
    );
    const details: HTMLElement = await choose(view, "poteki", "2 · decal\\decal_poteki");

    expect(
      within(details).getByText("decal\\decal_poteki · a checker stands in: Nothing in the mounted roots answers to it")
    ).toBeInTheDocument();
  });

  it("says a texture no resident sector has asked for has not been read", async () => {
    const view: RenderResult = await renderPanel();
    const details: HTMLElement = await choose(view, "wall_panel", "0 · wall\\wall_panel");

    expect(within(details).getByText("wall\\wall_panel · not read yet")).toBeInTheDocument();
    // Nothing is resident in this test, so no geometry is measured.
    expect(
      within(details).getByText("Not read yet: the renderer says how much it draws once the level is resident.")
    ).toBeInTheDocument();
  });

  it("shows what the viewport counted the chosen entry drawing", async () => {
    const view: RenderResult = await renderPanel(undefined, (container: Container) =>
      mockCommandAnswer(
        container.get(LevelResidencyService).resident,
        AsyncState.ready({
          ...EMPTY_LEVEL_RESIDENT,
          surfaces: new Map(
            [0, 1, 2, 3].map((shaderId) => [shaderId, { drawables: 2, narrowest: null, span: null, triangles: 70 }])
          ),
        })
      )
    );

    const details: HTMLElement = await choose(view, "poteki", "2 · decal\\decal_poteki");

    expect(within(details).getByText("2 drawables · 70 triangles · 35.0 each")).toBeInTheDocument();
  });

  it("chooses the entry a surface clicked in the viewport draws with, clearing a filter that hides it", async () => {
    let viewport: Nullable<LevelViewportService> = null;
    const view: RenderResult = await renderPanel(undefined, (container: Container) => {
      viewport = container.get(LevelViewportService);
    });
    const filter: HTMLElement = view.getByRole("textbox", { name: "Filter surfaces" });

    await userEvent.click(filter);

    await userEvent.paste("default");
    act(() =>
      (viewport as unknown as LevelViewportService).notePicked({
        isImpostor: false,
        kind: ELevelPick.SURFACE,
        mesh: null,
        place: null,
        point: { x: 0, y: 0, z: 0 },
        sector: 3,
        shaderId: 3,
      })
    );

    expect(await view.findByTestId("level-surface-details")).toHaveTextContent(
      "3 · effects\\wallmarkmult · decal\\decal_rza_a"
    );
    expect(filter).toHaveValue("");

    act(() => (viewport as unknown as LevelViewportService).notePicked(null));

    await waitFor(() => expect(view.queryByTestId("level-surface-details")).not.toBeInTheDocument());
  });

  // A new table can renumber its entries, so the entry is matched by its shader and textures.
  it("keeps the entry chosen across its table read anew, and chooses nothing once it is gone", async () => {
    let container: Nullable<Container> = null;
    const view: RenderResult = await renderPanel(undefined, (it: Container) => {
      container = it;
    });

    async function reread(revision: number, table: Array<XraySurfaceDescriptor>): Promise<void> {
      const held: Container = container as unknown as Container;
      const load: LevelLoadService = held.get(LevelLoadService);

      mockIpcCommands({ [ELevelsCommand.DESCRIBE_SURFACES]: mockLevelPartAnswer(table, revision) });
      act(() =>
        held.get(EventBus).emit<SessionChange>(SESSION_CHANGE_EVENT, {
          revision,
          root: { kind: "kept" },
          sessionId: load.level.value?.selected.sessionId as string,
          staleParts: [LEVEL_SURFACES_PART],
          isViewRenewed: false,
        })
      );
      await waitFor(() => expect(load.surfaces.snapshot?.revision).toBe(revision));
    }

    await choose(view, "decal", "2 · decal\\decal_poteki");
    await reread(1, [TABLE[0], TABLE[1], TABLE[3], TABLE[2]]);

    expect(await view.findByTestId("level-surface-details")).toHaveTextContent(
      "3 · effects\\wallmarkmult · decal\\decal_poteki"
    );
    expect(view.getByRole("textbox", { name: "Filter surfaces" })).toHaveValue("decal");

    await reread(2, [TABLE[0], TABLE[1], TABLE[3]]);

    await waitFor(() => expect(view.queryByTestId("level-surface-details")).not.toBeInTheDocument());
  });
});
