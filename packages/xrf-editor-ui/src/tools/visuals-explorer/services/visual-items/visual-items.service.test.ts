import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { EItemsCommand } from "@xrf/ipc/commands/items";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { AssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { ICON_VIEWS, IconView, IconViewEntry } from "@xrf/ipc/types/xrf-icon-renderer";
import { EItemCategory, EItemIconSource, ItemIconSource, ItemList } from "@xrf/ipc/types/xrf-item";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Maybe, Nullable } from "@xrf/types";

import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { mockSelectedVisual } from "@/core/visuals/fixtures/visual.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { mockItem, mockItemList } from "@/tools/visuals-explorer/fixtures/visual-items.mocks";
import { DEFAULT_VISUAL_ICON_SETTINGS } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { IVisualItem } from "@/tools/visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

import { VisualItemsService } from "./visual-items.service";

const ITEM: IVisualItem = {
  ...mockItem("wpn_knife", {
    category: EItemCategory.MELEE,
    icon: { cells: { columns: 2, rows: 1 }, source: { kind: EItemIconSource.SHEET, cells: mockRect() } },
  }),
  isModelFound: true,
  visual: "meshes\\wpn\\wpn_knife.ogf",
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

    iconService.setSettings({ ...DEFAULT_VISUAL_ICON_SETTINGS, density: 200, pitch: 60 });
    await service.open(ITEM);

    const view: Maybe<IconView> = ICON_VIEWS.find((it: IconViewEntry) => it.category === EItemCategory.MELEE)?.view;

    expect(service.item).toBe(ITEM);
    expect(iconService.isShown).toBe(true);
    expect(iconService.settings).toMatchObject({ ...view, columns: 2, density: 200, rows: 1 });
    expect(service.iconDefaults).toMatchObject({ ...view, columns: 2, density: 100, rows: 1 });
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

  it("lists the items again once an icon is saved, the one on screen among them", async () => {
    const container: Container = mockVisualIconContainer();
    const service: VisualItemsService = container.get(VisualItemsService);
    const save = jest.fn(async (_section: Nullable<string>) => true);
    const rendered: ItemIconSource = {
      kind: EItemIconSource.RENDERED,
      texture: "textures\\ui\\item_icons\\wpn_knife.dds",
    };
    const lists: Array<ItemList> = [
      mockItemList([ITEM]),
      mockItemList([{ ...ITEM, icon: { ...ITEM.icon, source: rendered } }]),
    ];

    Object.defineProperty(container.get(VisualIconService), "save", { configurable: true, value: save });

    mockIpcCommands({
      [EItemsCommand.LIST_ITEMS]: () => lists.shift() as ItemList,
      [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({ source })
      ),
    });

    await container.get(VisualsBrowseService).open("C:\\gamedata");
    await service.read();
    await service.read();
    await service.open(service.items[0]);

    expect(service.item?.icon.source.kind).toBe(EItemIconSource.SHEET);

    await service.saveIcon();

    expect(save).toHaveBeenCalledWith("wpn_knife");
    expect(service.item?.icon.source).toEqual(rendered);
    expect(lists).toHaveLength(0);
  });
});
