import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { AssetSource } from "@xrf/ipc/types/xrf-editor-core";

import { mockEquipmentSprite } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { mockSelectedVisual } from "@/core/visuals/fixtures/visual.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { IVisualItem } from "@/tools/visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";

import { VisualItemsService } from "./visual-items.service";

const ITEM: IVisualItem = {
  isModelFound: true,
  sprite: mockEquipmentSprite("wpn_pm", { h: 1, w: 2 }),
  visual: "meshes\\wpn\\wpn_pm.ogf",
};

describe("VisualItemsService", () => {
  beforeEach(() => {
    localStorage.clear();
    resetMockInvoke();
  });

  it("applies its mobx annotations", () => {
    const service: VisualItemsService = mockVisualIconContainer().get(VisualItemsService);

    expect(isComputedProp(service, "items")).toBe(true);
    expect(isComputedProp(service, "item")).toBe(true);
    expect(isComputedProp(service, "addons")).toBe(true);
  });

  it("shows an item opened as its icon, in its own cells", async () => {
    const container: Container = mockVisualIconContainer();
    const service: VisualItemsService = container.get(VisualItemsService);
    const iconService: VisualIconService = container.get(VisualIconService);

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({ source })
      ),
    });

    await service.open(ITEM);

    expect(service.item).toBe(ITEM);
    expect(iconService.isShown).toBe(true);
    expect(iconService.settings).toMatchObject({ columns: 2, rows: 1 });
  });

  it("leaves the icon as it was where the item's model did not open", async () => {
    const container: Container = mockVisualIconContainer();
    const service: VisualItemsService = container.get(VisualItemsService);
    const iconService: VisualIconService = container.get(VisualIconService);

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(() => {
        throw new Error("not there");
      }),
    });

    await service.open(ITEM);

    expect(service.item).toBeNull();
    expect(iconService.isShown).toBe(false);
    expect(iconService.settings).toMatchObject({ columns: 5, rows: 2 });
  });
});
