import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container } from "@wirestate/core";
import { EAssetsBulkRoute } from "@xrf/ipc/commands/assets-bulk";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import {
  listMockBulkCalls,
  mockIpcBulkRoutes,
  mockIpcCommands,
  resetMockBulk,
  resetMockInvoke,
} from "@xrf/ipc/testing";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";

import { AssetService } from "@/core/assets/services";
import { mockImageLoading } from "@/fixtures/mocks/image.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

import { VisualItemPicturesService } from "./visual-item-pictures.service";

const TEXTURE: string = "textures\\ui\\item_icons\\wpn_pm.dds";

/** The pictures of a folder that is open. */
async function mockPictures(): Promise<{ assets: AssetService; service: VisualItemPicturesService }> {
  const container: Container = mockVisualIconContainer();

  mockIpcBulkRoutes({ [EAssetsBulkRoute.READ_TEXTURE]: new ArrayBuffer(4) });
  mockIpcCommands({
    [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
  });

  await container.get(VisualsBrowseService).open("C:\\gamedata");

  return { assets: container.get(AssetService), service: container.get(VisualItemPicturesService) };
}

describe("VisualItemPicturesService", () => {
  beforeEach(() => {
    localStorage.clear();
    resetMockBulk();
    resetMockInvoke();
    mockImageLoading();
  });

  it("reads a texture once, however many icons are drawn from it", async () => {
    const { assets, service } = await mockPictures();

    await Promise.all([service.read(TEXTURE), service.read(TEXTURE)]);
    await service.read(TEXTURE);

    expect(service.find(TEXTURE)?.src).toMatch(/^blob:/);
    expect(listMockBulkCalls(EAssetsBulkRoute.READ_TEXTURE)).toHaveLength(1);
    expect(assets.heldCount).toBe(1);
  });

  it("lets go of every picture, and of one still being read", async () => {
    const { assets, service } = await mockPictures();

    await service.read(TEXTURE);

    const reading: Promise<void> = service.read("textures\\ui\\ui_icon_equipment.dds");

    service.clear();

    await reading;

    expect(service.find(TEXTURE)).toBeNull();
    expect(service.find("textures\\ui\\ui_icon_equipment.dds")).toBeNull();
    expect(assets.heldCount).toBe(0);
  });
});
