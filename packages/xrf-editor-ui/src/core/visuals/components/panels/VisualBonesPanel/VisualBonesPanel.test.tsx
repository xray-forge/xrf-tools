import { describe, expect, it } from "@jest/globals";
import { fireEvent, RenderResult, within } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";

import { VISUAL_INSPECTION } from "@/core/visuals/components/panels/visual-inspection";
import { VisualBonesPanel } from "@/core/visuals/components/panels/VisualBonesPanel/VisualBonesPanel";
import {
  mockPackedSubmesh,
  mockSelectedVisual,
  mockVisualBone,
  MockVisualBuffer,
  mockVisualDescription,
} from "@/core/visuals/fixtures/visual.mocks";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";

async function renderPanel(): Promise<{ render: RenderResult; service: VisualsService }> {
  const buffer: MockVisualBuffer = new MockVisualBuffer();
  const selected: SelectedVisualDescription = mockSelectedVisual({
    description: mockVisualDescription({
      submeshes: [mockPackedSubmesh(buffer)],
      bufferLength: buffer.byteLength,
      bones: [
        mockVisualBone({ name: "wpn_body", parent: "" }),
        mockVisualBone({ name: "wpn_scope", parent: "wpn_body" }),
      ],
    }),
  });

  mockIpcCommands({
    [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
  });

  const container: Container = mockContainer([
    VisualLoadService,
    VisualMotionService,
    VisualsService,
    // Panels resolve the visual through this token, which a tool binds.
    { token: VISUAL_INSPECTION, factory: (it: Container) => it.get(VisualsService) },
  ]);
  const service: VisualsService = container.get(VisualsService);

  await service.openFile("C:\\gamedata\\wpn_ak74.ogf");

  return { render: renderWithProviders(<VisualBonesPanel />, { container }), service };
}

describe("VisualBonesPanel", () => {
  it("highlights a bone on one click, since drawing the selection is not opening anything", async () => {
    const { render, service } = await renderPanel();

    // Scoped to the tree, because the visibility section also names addon bones.
    const label: HTMLElement = within(render.getByRole("tree")).getByText("wpn_scope");

    // Root bones start expanded, so a child is already visible.
    fireEvent.click(label);

    expect(service.highlightedBone).toBe("wpn_scope");
    expect(label.closest("[role='treeitem']")).toHaveAttribute("aria-selected", "true");
  });
});
