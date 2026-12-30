import { describe, expect, it } from "@jest/globals";
import { act, fireEvent, RenderResult, waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";
import { VisualMotionBake, VisualMotionDependency } from "@xrf/ipc/types/xrf-visual";

import {
  mockPackedSubmesh,
  mockSelectedVisual,
  MockVisualBuffer,
  mockVisualDescription,
  mockVisualMotionBake,
} from "@/core/visuals/fixtures/visual.mocks";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { mockSessionRead, mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";

import { VisualMotionsPanel } from "./VisualMotionsPanel";

function mockMotionRef(reference: string = "actors\\stalker_animation"): VisualMotionDependency {
  return {
    reference,
    resolution: {
      kind: "resolved",
      searchPath: "installation",
      assets: [{ container: { kind: "archive", path: "C:\\game\\db" }, logicalPath: `meshes\\${reference}.omf` }],
    },
  };
}

async function renderPanel(
  motions: Array<VisualMotionDependency>,
  names: Array<string> = []
): Promise<{ render: RenderResult; container: Container; listCalls: () => number }> {
  const buffer: MockVisualBuffer = new MockVisualBuffer();
  const selected: SelectedVisualDescription = mockSelectedVisual({
    dependencies: { motions, textures: [] },
    description: mockVisualDescription({
      submeshes: [mockPackedSubmesh(buffer)],
      bufferLength: buffer.byteLength,
      embeddedMotions: [],
    }),
  });

  const bake: VisualMotionBake = mockVisualMotionBake({ frameCount: 4, boneCount: 1 });

  let listed: number = 0;

  mockIpcCommands({
    [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
    [EVisualsCommand.LIST_MOTIONS]: mockSessionRead(() => {
      listed += 1;

      return names;
    }),
    [EVisualsCommand.OPEN_MOTION]: mockSessionResponse((parameters?: Record<string, unknown>) => ({
      ...bake,
      name: String((parameters as { name: string }).name),
    })),
  });

  const container: Container = mockContainer([VisualLoadService, VisualMotionService, VisualsService]);

  await container.get(VisualsService).openFile("C:\\gamedata\\meshes\\stalker.ogf");

  const render: RenderResult = renderWithProviders(<VisualMotionsPanel />, { container });

  if (motions.length) {
    await act(async () => await container.get(VisualMotionService).list());
  }

  return { container, listCalls: () => listed, render };
}

describe("VisualMotionsPanel", () => {
  it("gathers what the visual plays into families, and offers no transport before a pose", async () => {
    // Groups start collapsed, since a stalker lists about 2,500 motions.
    const { render } = await renderPanel([mockMotionRef()], ["stand_idle_0", "stand_idle_1"]);

    expect(await render.findByText("stand (2)")).toBeInTheDocument();
    expect(render.queryByText("stand_idle_0")).toBeNull();

    fireEvent.dblClick(render.getByText("stand (2)"));

    expect(await render.findByText("stand_idle_0")).toBeInTheDocument();
    expect(render.getByText("stand_idle_1")).toBeInTheDocument();

    // Nothing is posed yet, so there are no frames to play.
    expect(render.getByRole("button", { name: "Play" })).toBeDisabled();
    expect(render.getByText("0 / 0")).toBeInTheDocument();
  });

  it("reads no animation file for a model that references none", async () => {
    // Listing motions reads every referenced animation file, and a static model has none.
    const { render, listCalls } = await renderPanel([]);

    expect(render.getByText("No motions. Resolved from the visual's omf motion refs.")).toBeInTheDocument();
    expect(render.queryByRole("textbox", { name: "Filter motions" })).toBeNull();
    expect(listCalls()).toBe(0);
  });

  it("opens what a filter matched, because a closed family reads as no answer", async () => {
    const { render } = await renderPanel(
      [mockMotionRef()],
      ["stand_idle_0", "stand_idle_1", "crouch_walk_fwd", "crouch_walk_back"]
    );

    await render.findByText("stand (2)");

    fireEvent.change(render.getByRole("textbox", { name: "Filter motions" }), { target: { value: "walk_fwd" } });

    expect(await render.findByText("crouch_walk_fwd")).toBeInTheDocument();
    expect(render.queryByText("crouch_walk_back")).toBeNull();
    expect(render.queryByText("stand (2)")).toBeNull();

    fireEvent.click(render.getByRole("button", { name: "Clear filter" }));

    expect(await render.findByText("stand (2)")).toBeInTheDocument();
    expect(render.getByRole("textbox", { name: "Filter motions" })).toHaveValue("");
    expect(render.getByRole("textbox", { name: "Filter motions" })).toHaveFocus();
  });

  it("says how much it searched when a filter matches nothing", async () => {
    const { render } = await renderPanel([mockMotionRef()], ["stand_idle_0", "crouch_walk_fwd"]);

    await render.findByText("stand_idle_0");

    fireEvent.change(render.getByRole("textbox", { name: "Filter motions" }), { target: { value: "swim" } });

    expect(await render.findByText("No motion of the 2 this visual plays matches that.")).toBeInTheDocument();
  });

  it("poses on activation rather than on selection, since a bake is work", async () => {
    const { render, container } = await renderPanel([mockMotionRef()], ["stand_idle_0"]);

    const row: HTMLElement = await render.findByText("stand_idle_0");

    // Posing on selection would bake a motion for every arrow key pressed in the list.
    fireEvent.click(row);

    expect(container.get(VisualMotionService).posed.value).toBeNull();

    fireEvent.dblClick(row);

    await waitFor(() => expect(container.get(VisualMotionService).frameCount).toBe(4));

    expect(render.getByText(/\d+ \/ 4/)).toBeInTheDocument();
    expect(render.getByRole("button", { name: "Pause" })).toBeEnabled();
  });

  it("names the omf files the engine loads beside what it plays", async () => {
    const { render } = await renderPanel([mockMotionRef("actors\\stalker_animation")], ["stand_idle_0"]);

    expect(await render.findByText("Motion refs (1)")).toBeInTheDocument();
    expect(render.getByText("actors\\stalker_animation")).toBeInTheDocument();
  });
});

describe("VisualMotionsPanel listing", () => {
  it("says it is reading, rather than claiming the visual plays nothing", async () => {
    resetMockInvoke();

    const buffer: MockVisualBuffer = new MockVisualBuffer();

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(
        mockSelectedVisual({
          dependencies: { motions: [mockMotionRef()], textures: [] },
          description: mockVisualDescription({
            submeshes: [mockPackedSubmesh(buffer)],
            bufferLength: buffer.byteLength,
          }),
        })
      ),
      // Never settles, like a listing still reading the animation files.
      [EVisualsCommand.LIST_MOTIONS]: mockSessionRead(() => new Promise<Array<string>>(() => {})),
    });

    const container: Container = mockContainer([VisualLoadService, VisualMotionService, VisualsService]);

    await container.get(VisualsService).openFile("C:\\gamedata\\meshes\\stalker.ogf");

    const render: RenderResult = renderWithProviders(<VisualMotionsPanel />, { container });

    expect(
      await render.findByText("Listing motions. Every animation file the visual references is read once.")
    ).toBeInTheDocument();
  });
});
