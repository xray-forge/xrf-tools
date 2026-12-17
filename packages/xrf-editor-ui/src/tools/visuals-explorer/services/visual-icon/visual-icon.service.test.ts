import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { Container } from "@wirestate/core";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { EVisualsBulkRoute } from "@xrf/ipc/commands/visuals-bulk";
import {
  listMockBulkCalls,
  listMockInvokeCalls,
  mockIpcBulkRoutes,
  mockIpcCommands,
  resetMockBulk,
  resetMockChannels,
  resetMockInvoke,
} from "@xrf/ipc/testing";
import { ERenderViewportEvent, RenderViewOptions } from "@xrf/ipc/types/xrf-renderer-contract";

import { toUnfinishedIcon } from "@/core/icons/lib/icon-settings";
import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import {
  mockLoadedVisual,
  mockSelectedVisual,
  mockVisualBone,
  mockVisualDescription,
} from "@/core/visuals/fixtures/visual.mocks";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { mockSessionRead } from "@/fixtures/mocks/session.mocks";
import { flush } from "@/fixtures/utils/promise";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { IVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualsService } from "@/tools/visuals-explorer/services/visuals";

const VIEWPORT: number = 3;
const SCENE: number = 4;

/** Past any edit's rest. */
const RESTED: number = 1000;

interface IMockIcon {
  service: VisualIconService;
  visualsService: VisualsService;
  viewport: NativeViewportService;
}

async function settle(): Promise<void> {
  await flush();
  await jest.advanceTimersByTimeAsync(RESTED);
  await flush();
}

function getShownOptions(): RenderViewOptions {
  return listMockInvokeCalls(ERenderCommand.SET_VIEW_OPTIONS).at(-1)?.options as RenderViewOptions;
}

/** A model drawn whole in a viewport, its icon view off. */
async function mockIcon(
  measure: () => unknown = () => ({ center: { x: 1, y: 2, z: 3 }, radius: 0.5 })
): Promise<IMockIcon> {
  mockIpcCommands({
    [ERenderCommand.ATTACH_VIEWPORT]: VIEWPORT,
    [EVisualsCommand.MEASURE_MODEL]: mockSessionRead(measure) as never,
    [EVisualsCommand.SHOW_MODEL]: SCENE,
  });
  mockIpcBulkRoutes({ [EVisualsBulkRoute.CAPTURE_ICON]: new Uint8Array([1, 2, 3]) });

  const container: Container = mockVisualIconContainer();

  mockLoadedVisual(
    container.get(VisualLoadService),
    mockSelectedVisual({
      description: mockVisualDescription({
        bones: [
          mockVisualBone({ name: "wpn_body" }),
          mockVisualBone({ name: "wpn_scope", parent: "wpn_body", parentIndex: 0 }),
        ],
      }),
    })
  );

  const viewport: NativeViewportService = container.get(NativeViewportService);

  viewport.attach(document.createElement("div"));
  await flush();
  getMockViewportEvents().onmessage({
    kind: ERenderViewportEvent.LOAD,
    report: mockRenderLoadReport({ isReady: true, scene: SCENE }),
  });
  await flush();

  return { service: container.get(VisualIconService), viewport, visualsService: container.get(VisualsService) };
}

describe("VisualIconService", () => {
  let urls: number = 0;

  beforeEach(() => {
    jest.useFakeTimers({ doNotFake: ["nextTick", "queueMicrotask", "setImmediate"] });
    localStorage.clear();
    resetMockInvoke();
    resetMockChannels();
    resetMockBulk();
    urls = 0;
    URL.createObjectURL = jest.fn(() => `blob:${++urls}`);
    URL.revokeObjectURL = jest.fn();
  });

  afterEach(() => {
    jest.useRealTimers();
  });

  it("shows the model live and takes the same picture once its edit rests", async () => {
    const { service, viewport } = await mockIcon();

    expect(getShownOptions().asset.object).toBeNull();

    service.setShown(true);
    await settle();

    const [taken] = listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON);

    expect(taken).toMatchObject({
      capture: { center: [1, 2, 3], height: 400, radius: 0.5, width: 1000 },
      viewport: VIEWPORT,
    });
    expect(getShownOptions().asset.object).toEqual(taken.capture);
    expect(service.icon.value).toBe("blob:1");

    service.setShown(false);
    await flush();

    expect(getShownOptions().asset.object).toBeNull();
    expect(URL.revokeObjectURL).toHaveBeenCalledWith("blob:1");

    viewport.dispose();
  });

  it("shows the icon without its finishing effects while compared, and takes no picture for it", async () => {
    const { service, viewport } = await mockIcon();
    const settings: IVisualIconSettings = toUnfinishedIcon(service.settings);

    service.setSettings(settings);
    service.setShown(true);
    await settle();

    expect(service.canCompare).toBe(false);
    expect(service.unfinished).toBeNull();
    resetMockBulkCalls();

    service.setSettings({ ...settings, look: { ...settings.look, reflections: 1, sharpness: 0.5 } });
    await settle();

    expect(listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON).map(({ capture }) => capture.look)).toEqual([
      { ...settings.look, reflections: 1, sharpness: 0.5 },
      { ...settings.look, reflections: 0, sharpness: 0 },
    ]);
    expect(service.canCompare).toBe(true);
    expect([service.icon.value, service.unfinished]).toEqual(["blob:2", "blob:3"]);

    service.setCompared(true);
    await settle();
    expect(getShownOptions().asset.object?.look.reflections).toBe(0);

    service.setCompared(false);
    await settle();
    expect(getShownOptions().asset.object?.look.reflections).toBe(1);
    expect(listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON)).toHaveLength(2);

    service.setShown(false);
    expect(URL.revokeObjectURL).toHaveBeenCalledWith("blob:2");
    expect(URL.revokeObjectURL).toHaveBeenCalledWith("blob:3");

    viewport.dispose();
  });

  it("takes one icon for a run of edits, of the last, and then its comparison", async () => {
    const { service, viewport } = await mockIcon();

    service.setShown(true);
    await settle();
    resetMockBulkCalls();

    for (const yaw of [1, 2, 3]) {
      service.setSettings({ ...service.settings, yaw });
      await flush();
    }

    expect(getShownOptions().asset.object?.yaw).toBe(3);
    expect(listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON)).toHaveLength(0);

    await settle();

    expect(listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON).map(({ capture }) => capture.yaw)).toEqual([3, 3]);

    viewport.dispose();
  });

  it("measures and takes the model again as it stands otherwise, even within the same sphere", async () => {
    const { service, viewport, visualsService } = await mockIcon();

    service.setShown(true);
    await settle();
    resetMockBulkCalls();

    visualsService.toggleBoneVisibility("wpn_scope");
    await settle();

    expect(listMockInvokeCalls(EVisualsCommand.MEASURE_MODEL).at(-1)?.request.hiddenBones).toEqual([1]);
    expect(listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON)).toHaveLength(2);

    viewport.dispose();
  });

  it("says so where nothing of the model is drawn, and takes nothing", async () => {
    const { service, viewport } = await mockIcon(() => null);

    service.setShown(true);
    await settle();

    expect(service.icon.error?.message).toContain("Nothing of this model");
    expect(service.canSave).toBe(false);
    expect(listMockBulkCalls(EVisualsBulkRoute.CAPTURE_ICON)).toHaveLength(0);

    viewport.dispose();
  });
});

/** Forgets the pictures taken so far, the route still answering. */
function resetMockBulkCalls(): void {
  resetMockBulk();
  mockIpcBulkRoutes({ [EVisualsBulkRoute.CAPTURE_ICON]: new Uint8Array([1, 2, 3]) });
}
