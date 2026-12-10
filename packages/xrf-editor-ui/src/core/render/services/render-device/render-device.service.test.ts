import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container } from "@wirestate/core";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import {
  getMockChannelsHandedTo,
  MockChannel,
  mockIpcCommands,
  resetMockChannels,
  resetMockInvoke,
} from "@xrf/ipc/testing";
import { ERenderBackend, RenderDeviceReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { mockRenderDeviceReport } from "@/core/render/fixtures/render.mocks";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { mockContainer } from "@/fixtures/utils/container";
import { flush } from "@/fixtures/utils/promise";

/** The channel the last watch handed the renderer. */
function getDevices(): MockChannel<Nullable<RenderDeviceReport>> {
  return getMockChannelsHandedTo(ERenderCommand.WATCH_DEVICE).at(-1) as MockChannel<Nullable<RenderDeviceReport>>;
}

describe("RenderDeviceService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
  });

  it("knows no GPU until the renderer names the one it draws on, and none again once it lets it go", () => {
    const container: Container = mockContainer();
    const service: RenderDeviceService = container.get(RenderDeviceService);
    const device: RenderDeviceReport = mockRenderDeviceReport({ backend: ERenderBackend.VULKAN });

    container.provision();

    expect(getMockChannelsHandedTo(ERenderCommand.WATCH_DEVICE)).toHaveLength(1);
    expect(service.device).toBeNull();

    getDevices().onmessage(device);

    expect(service.device).toEqual(device);

    getDevices().onmessage(null);

    expect(service.device).toBeNull();

    container.deprovision();
  });

  it("knows no GPU where the renderer refused the watch", async () => {
    mockIpcCommands({ [ERenderCommand.WATCH_DEVICE]: () => Promise.reject(new Error("no window")) });

    const container: Container = mockContainer();
    const service: RenderDeviceService = container.get(RenderDeviceService);

    container.provision();
    await flush();

    expect(service.device).toBeNull();

    container.deprovision();
  });
});
