import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { EItemsCommand } from "@xrf/ipc/commands/items";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { AssetSource } from "@xrf/ipc/types/xrf-editor-core";
import {
  DEFAULT_ICON_DENSITY,
  DEFAULT_ICON_VIEW,
  ICON_PRESETS,
  IconRenderConfig,
  IconView,
} from "@xrf/ipc/types/xrf-icon-renderer";
import {
  EItemCategory,
  EItemIconRender,
  EItemIconSource,
  ItemIconSource,
  ItemList,
  VANILLA_ICON_CELL_SIZE,
} from "@xrf/ipc/types/xrf-item";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Nullable } from "@xrf/types";

import { mockIconSettings, mockItem, mockItemList } from "@/core/icons/fixtures/item.mocks";
import { TIconLook } from "@/core/icons/lib/icon-settings";
import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { mockSelectedVisual } from "@/core/visuals/fixtures/visual.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockVisualIconContainer } from "@/tools/xray-visuals-explorer/fixtures/visual-icon.mocks";
import {
  DEFAULT_VISUAL_ICON_SETTINGS,
  getDefaultVisualIconSettings,
} from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-settings";
import { IVisualItem } from "@/tools/xray-visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/xray-visuals-explorer/services/visual-icon";
import { VisualsBrowseService } from "@/tools/xray-visuals-explorer/services/visuals-browse";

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
    const look: TIconLook = { ...DEFAULT_VISUAL_ICON_SETTINGS.look, contrast: 1.3 };
    const view: IconView = { ...DEFAULT_ICON_VIEW, yaw: -68 };

    mockIpcCommands({
      [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({ source })
      ),
      [EItemsCommand.READ_ICON]: () =>
        mockIconSettings(ITEM, { hiddenBones: [], look: ICON_PRESETS[0].look, view, visual: null }),
    });

    await container.get(VisualsBrowseService).open("C:\\gamedata");
    iconService.setSettings({ ...DEFAULT_VISUAL_ICON_SETTINGS, density: VANILLA_ICON_CELL_SIZE, look, pitch: 60 });
    await service.open(ITEM);

    expect(service.item).toBe(ITEM);
    expect(iconService.isShown).toBe(true);
    expect(iconService.settings).toMatchObject({ ...view, columns: 2, density: VANILLA_ICON_CELL_SIZE, look, rows: 1 });
    expect(service.iconDefaults).toMatchObject({ ...view, columns: 2, density: DEFAULT_ICON_DENSITY, rows: 1 });
  });

  it("opens an item as the section its configs name draws it, and writes it back as one", async () => {
    const container: Container = mockVisualIconContainer();
    const service: VisualItemsService = container.get(VisualItemsService);
    const iconService: VisualIconService = container.get(VisualIconService);
    const render: IconRenderConfig = {
      hiddenBones: ["wpn_strap"],
      look: ICON_PRESETS[2].look,
      view: { ...DEFAULT_ICON_VIEW, yaw: 12 },
      visual: "meshes\\wpn\\wpn_knife_icon.ogf",
    };
    const write = jest.fn((_request: { name: string; config: IconRenderConfig }) => "[icon_wpn_knife]");

    mockIpcCommands({
      [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({ source })
      ),
      [EItemsCommand.READ_ICON]: () => mockIconSettings(ITEM, render),
      [EItemsCommand.WRITE_ICON_SECTION]: write,
    });

    await container.get(VisualsBrowseService).open("C:\\gamedata");
    await service.open({ ...ITEM, iconRender: { kind: EItemIconRender.SECTION, name: "icon_knife" } });

    expect(service.item?.section).toBe("wpn_knife");
    expect(iconService.settings).toMatchObject({ ...render.view, look: render.look });
    expect(iconService.settings).toEqual(service.iconDefaults);
    expect(await service.writeSection()).toBe("[icon_wpn_knife]");
    expect(write.mock.calls[0][0]).toMatchObject({ config: render, name: "icon_wpn_knife" });
  });

  it("opens an item all the same where how it is drawn cannot be read", async () => {
    const container: Container = mockVisualIconContainer();
    const service: VisualItemsService = container.get(VisualItemsService);

    mockIpcCommands({
      [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({ source })
      ),
      [EItemsCommand.READ_ICON]: () => {
        throw new Error("no icon is drawn by a 'yaww'");
      },
    });

    await container.get(VisualsBrowseService).open("C:\\gamedata");
    await service.open({ ...ITEM, iconRender: { kind: EItemIconRender.SECTION, name: "icon_knife" } });

    expect(service.item?.section).toBe("wpn_knife");
    expect(container.get(VisualIconService).isShown).toBe(true);
    expect(service.iconDefaults).toEqual(getDefaultVisualIconSettings(ITEM, null));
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
      [EItemsCommand.READ_ICON]: () => mockIconSettings(ITEM),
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
