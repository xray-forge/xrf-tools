import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container } from "@wirestate/core";
import { runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { ETexturesCommand } from "@xrf/ipc/commands/textures";
import { listMockInvokeCalls, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { ViewportEvent } from "@xrf/ipc/types/xrf-editor-render";
import { ETextureSurfaceAlpha, ETextureSurfaceShape } from "@xrf/ipc/types/xrf-editor-textures";
import {
  ERenderTextureGroup,
  ERenderTextureState,
  ERenderViewportEvent,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCameraCommand } from "@xrf/ipc/types/xrf-world";

import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { MOCK_TEXTURE, mockTextureDescription } from "@/core/textures/fixtures/texture.mocks";
import { DEFAULT_TEXTURE_LIGHTING } from "@/core/textures/lib/texture-lighting";
import { TextureRenderService } from "@/core/textures/services/texture-render";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureViewService } from "@/core/textures/services/texture-view";
import { mockContainer } from "@/fixtures/utils/container";
import { flush } from "@/fixtures/utils/promise";

function emit(event: ViewportEvent): void {
  getMockViewportEvents().onmessage(event);
}

/** The scene the mocked renderer draws every texture shown as. */
const SCENE: number = 6;

/** The bindings a texture tool's viewport needs. */
function mockTextureContainer(): Container {
  return mockContainer([
    TextureSelectionService,
    TextureViewService,
    NativeViewportService,
    TextureRenderService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (container: Container) => [container.get(TextureRenderService)] },
  ]);
}

async function mockAttached(): Promise<{
  container: Container;
  service: TextureRenderService;
  viewport: NativeViewportService;
}> {
  mockIpcCommands({ [ERenderCommand.ATTACH_VIEWPORT]: 5, [ETexturesCommand.SHOW_TEXTURE]: SCENE });

  const container: Container = mockTextureContainer();

  runInAction(() => {
    container.get(TextureSelectionService).selected = AsyncState.ready(mockTextureDescription());
  });

  const viewport: NativeViewportService = container.get(NativeViewportService);

  viewport.attach(document.createElement("div"));
  await flush();

  return { container, service: container.get(TextureRenderService), viewport };
}

describe("TextureRenderService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
  });

  it("starts nothing until a view attaches", () => {
    mockTextureContainer().get(NativeViewportService);

    expect(listMockInvokeCalls(ERenderCommand.ATTACH_VIEWPORT)).toHaveLength(0);
  });

  it("shows the selected texture on the body its view asks for, and again as either changes", async () => {
    const { container, viewport } = await mockAttached();
    const viewService: TextureViewService = container.get(TextureViewService);

    viewService.setOptions({
      ...viewService.options,
      alpha: ETextureSurfaceAlpha.CUT_OUT,
      shape: ETextureSurfaceShape.SPHERE,
    });
    await flush();

    const requests = listMockInvokeCalls(ETexturesCommand.SHOW_TEXTURE).map(
      ({ request }) => request as Record<string, unknown>
    );

    expect(requests).toHaveLength(2);
    expect(requests[0]).toMatchObject({ shape: ETextureSurfaceShape.PLANE, source: { reference: MOCK_TEXTURE } });
    expect(requests[1]).toMatchObject({ alpha: ETextureSurfaceAlpha.CUT_OUT, shape: ETextureSurfaceShape.SPHERE });

    runInAction(() => {
      container.get(TextureSelectionService).selected = AsyncState.idle();
    });
    await flush();

    expect(listMockInvokeCalls(ETexturesCommand.SHOW_TEXTURE).at(-1)?.request).toBeNull();

    viewport.dispose();
  });

  it("draws the body against the alpha checkerboard, under the view's light", async () => {
    const { viewport } = await mockAttached();
    const options = listMockInvokeCalls(ERenderCommand.SET_VIEW_OPTIONS).at(-1)?.options as RenderViewOptions;

    expect(options.asset.backdropCheckerboard).not.toBeNull();
    expect(options.asset.lighting).toMatchObject({ sunAzimuth: DEFAULT_TEXTURE_LIGHTING.sunAzimuth });
    expect(listMockInvokeCalls(ERenderCommand.SET_CAMERA)).toHaveLength(1);

    viewport.dispose();
  });

  // What the drag swung to is the view's to keep: the toolbar shows the number the body is lit by.
  it("keeps what a drag over the body swung the light to", async () => {
    const { container, service, viewport } = await mockAttached();

    service.dragLight(1, 0);

    expect(container.get(TextureViewService).lighting.sunAzimuth).not.toBe(DEFAULT_TEXTURE_LIGHTING.sunAzimuth);

    viewport.dispose();
  });

  it("says why the texture cannot be laid on the body, once the renderer has read it", async () => {
    const { service, viewport } = await mockAttached();

    mockIpcCommands({
      [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [
        {
          reference: MOCK_TEXTURE,
          state: { kind: ERenderTextureState.FAILED, reason: "Unknown pixel format" },
          group: ERenderTextureGroup.SURFACES,
        },
      ],
    });
    // A ready report of the texture shown before, still in the channel, asks nothing.
    emit({ kind: ERenderViewportEvent.LOAD, report: mockRenderLoadReport({ isReady: true, scene: SCENE - 1 }) });
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.DESCRIBE_TEXTURE_LOADS)).toHaveLength(0);

    emit({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({
        bytes: 0,
        isReady: true,
        scene: SCENE,
        sectors: 0,
        sectorsTotal: 0,
        textures: 1,
        texturesTotal: 1,
        textureBytes: 0,
      }),
    });
    await flush();

    expect(service.baseFailure).toBe("Unknown pixel format");

    viewport.dispose();
  });

  it("answers the viewport controls before anything is attached, and sends them once it is", async () => {
    const container: Container = mockTextureContainer();
    const unattached: TextureRenderService = container.get(TextureRenderService);

    expect(() => unattached.dolly(2)).not.toThrow();
    expect(() => unattached.reset()).not.toThrow();

    const { service, viewport } = await mockAttached();

    service.reset();
    await flush();

    expect(
      listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA).map(({ command }) => (command as { kind: string }).kind)
    ).toEqual([EWorldCameraCommand.RESET]);

    viewport.dispose();
  });
});
