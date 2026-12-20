import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container } from "@wirestate/core";
import { makeAutoObservable, runInAction } from "@wirestate/mobx";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { listMockInvokeCalls, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { ViewportEvent } from "@xrf/ipc/types/xrf-editor-render";
import {
  ERenderOverlay,
  ERenderTextureGroup,
  ERenderTextureState,
  ERenderViewportEvent,
  RenderObjectCapture,
  RenderViewOptions,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldCameraCommand } from "@xrf/ipc/types/xrf-world";

import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { EPictureBackdrop } from "@/core/render/lib/surface/picture-backdrop";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import {
  mockLoadedVisual,
  mockSelectedVisual,
  mockTextureDependency,
  mockVisualModelViews,
} from "@/core/visuals/fixtures/visual.mocks";
import { BIND_POSE, IVisualRenderSource, VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { EVisualTextureState } from "@/core/visuals/lib/visual-texture";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualRenderService } from "@/core/visuals/services/visual-render/visual-render.service";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { mockContainer } from "@/fixtures/utils/container";
import { flush } from "@/fixtures/utils/promise";

const VIEWPORT: number = 3;
/** The scene the mocked renderer draws every model shown as. */
const SCENE: number = 4;

function emit(event: ViewportEvent): void {
  getMockViewportEvents().onmessage(event);
}

function mockSource(overrides: Partial<IVisualRenderSource> = {}): IVisualRenderSource {
  return makeAutoObservable<IVisualRenderSource>(
    { hasBump: false, hiddenBoneIndices: new Set(), model: null, pose: BIND_POSE, sessionId: null, ...overrides },
    {},
    { deep: false }
  );
}

async function mockAttached(
  source: IVisualRenderSource,
  element: HTMLElement = document.createElement("div")
): Promise<{
  container: Container;
  service: VisualRenderService;
  viewport: NativeViewportService;
  viewService: VisualViewService;
}> {
  mockIpcCommands({ [ERenderCommand.ATTACH_VIEWPORT]: VIEWPORT, [EVisualsCommand.SHOW_MODEL]: SCENE });

  const container: Container = mockContainer([
    VisualLoadService,
    VisualViewService,
    NativeViewportService,
    VisualRenderService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (bound: Container) => [bound.get(VisualRenderService)] },
    { factory: () => source, token: VISUAL_RENDER_SOURCE },
  ]);
  const viewport: NativeViewportService = container.get(NativeViewportService);

  viewport.attach(element);
  await flush();

  return {
    container,
    service: container.get(VisualRenderService),
    viewport,
    viewService: container.get(VisualViewService),
  };
}

describe("VisualRenderService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
  });

  it("shows the open model's session at the toolbar's detail, and again as either changes", async () => {
    const source: IVisualRenderSource = mockSource({ model: mockVisualModelViews(), sessionId: "first" });
    const { viewport, viewService } = await mockAttached(source);

    viewService.setDetail(0.5);
    runInAction(() => (source.sessionId = "second"));
    await flush();

    expect(listMockInvokeCalls(EVisualsCommand.SHOW_MODEL).map(({ detail, sessionId }) => [sessionId, detail])).toEqual(
      [
        ["first", 0],
        ["first", 0.5],
        ["second", 0.5],
      ]
    );

    viewport.dispose();
  });

  it("stands the model in the source's motion frame, its hidden bones collapsed", async () => {
    const source: IVisualRenderSource = mockSource({ model: mockVisualModelViews(), sessionId: "first" });
    const { viewport } = await mockAttached(source);

    runInAction(() => {
      source.pose = { frame: 4, motion: "walk" };
      source.hiddenBoneIndices = new Set([2, 3]);
    });
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.POSE_MODEL).map(({ pose }) => pose)).toEqual([
      { ...BIND_POSE, hiddenBones: [] },
      { frame: 4, hiddenBones: [2, 3], motion: "walk" },
    ]);

    viewport.dispose();
  });

  it("draws the skeleton and the joint marker only while the skeleton is shown", async () => {
    const source: IVisualRenderSource = mockSource({
      highlightedJoint: [0, 1, 0],
      model: mockVisualModelViews({ hasSkeleton: true }),
      sessionId: "first",
    });
    const { viewport, viewService } = await mockAttached(source);

    function kinds(): Array<string> {
      return ((listMockInvokeCalls(ERenderCommand.SET_OVERLAYS).at(-1)?.overlays ?? []) as Array<{ kind: string }>).map(
        ({ kind }) => kind
      );
    }

    expect(kinds()).not.toContain(ERenderOverlay.SKELETON);

    viewService.setOptions({ ...viewService.options, isSkeletonVisible: true });
    await flush();

    expect(kinds()).toContain(ERenderOverlay.SKELETON);
    expect(kinds()).toContain(ERenderOverlay.POINTS);

    viewport.dispose();
  });

  it("shows a picture of the model alone on its backdrop, and the viewer's own view after it", async () => {
    const source: IVisualRenderSource = mockSource({ model: mockVisualModelViews(), sessionId: "first" });
    const { viewport, viewService } = await mockAttached(source);
    const object: RenderObjectCapture = { radius: 2, yaw: 30 } as RenderObjectCapture;

    function shown(): { checkerboard: boolean; helpers: number; object: unknown } {
      const { asset } = listMockInvokeCalls(ERenderCommand.SET_VIEW_OPTIONS).at(-1)?.options as RenderViewOptions;

      return {
        checkerboard: asset.backdropCheckerboard !== null,
        helpers: (listMockInvokeCalls(ERenderCommand.SET_OVERLAYS).at(-1)?.overlays as Array<unknown>).length,
        object: asset.object,
      };
    }

    const own = shown();

    viewService.setObject(object);
    await flush();
    expect(shown()).toEqual({ checkerboard: false, helpers: 0, object });

    viewService.setObjectBackdrop(EPictureBackdrop.CHECKERBOARD);
    await flush();
    expect(shown()).toEqual({ checkerboard: true, helpers: 0, object });

    viewService.setObject(null);
    await flush();
    expect(shown()).toEqual(own);
    expect(own).toMatchObject({ checkerboard: false, object: null });

    viewport.dispose();
  });

  it("sends the helpers for the scene of the model they are sized to, so a grid swaps with its model", async () => {
    const source: IVisualRenderSource = mockSource({ model: mockVisualModelViews(), sessionId: "first" });
    const { viewport } = await mockAttached(source);

    function sent(): Array<unknown> {
      return listMockInvokeCalls(ERenderCommand.SET_OVERLAYS).map(({ scene }) => scene);
    }

    expect(sent()).toEqual([SCENE]);

    // The next model is read before the renderer names its scene.
    mockIpcCommands({ [ERenderCommand.ATTACH_VIEWPORT]: VIEWPORT, [EVisualsCommand.SHOW_MODEL]: SCENE + 1 });
    runInAction(() => {
      source.model = mockVisualModelViews({ fit: { center: [0, 1, 0], radius: 4 } });
      source.sessionId = "second";
    });
    await flush();

    expect(sent()).toEqual([SCENE, SCENE + 1]);

    viewport.dispose();
  });

  // Clicking through a tree keeps the view the person turned to: only the first model a view shows is framed.
  it("frames the first model a view shows, and keeps the camera for the ones after", async () => {
    const source: IVisualRenderSource = mockSource({ model: mockVisualModelViews(), sessionId: "first" });
    const { service, viewport } = await mockAttached(source);

    function framings(): Array<number> {
      return [
        listMockInvokeCalls(ERenderCommand.SET_CAMERA).length,
        listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA).filter(
          ({ command }) => (command as { kind: string }).kind === EWorldCameraCommand.RESET
        ).length,
      ];
    }

    expect(framings()).toEqual([1, 1]);

    runInAction(() => (source.model = mockVisualModelViews({ fit: { center: [0, 1, 0], radius: 4 } })));
    await flush();

    expect(framings()).toEqual([1, 1]);

    service.resetCamera();
    await flush();

    expect(framings()).toEqual([2, 2]);

    viewport.dispose();
  });

  it("reveals the viewport once the model shown stands drawn whole, never on a frame of its grid", async () => {
    // The viewport attaches while the model still opens, and draws its grid until it is shown.
    const page: HTMLElement = document.createElement("div");
    const element: HTMLElement = document.createElement("div");

    page.style.background = "rgb(40, 50, 60)";
    page.append(element);
    document.body.append(page);

    const { viewport } = await mockAttached(mockSource({ model: mockVisualModelViews(), sessionId: "first" }), element);

    emit({ kind: ERenderViewportEvent.FRAME, report: { framesPerSecond: 60 } } as unknown as ViewportEvent);
    emit({ kind: ERenderViewportEvent.LOAD, report: mockRenderLoadReport({ isReady: false, scene: SCENE }) });
    await flush();

    expect(page.style.background).toBe("rgb(40, 50, 60)");

    emit({ kind: ERenderViewportEvent.LOAD, report: mockRenderLoadReport({ isReady: true, scene: SCENE }) });
    await flush();

    expect(page.style.background).toBe("transparent");

    viewport.dispose();
    page.remove();
  });

  it("notes what became of the model's textures once the viewport holds it whole", async () => {
    const source: IVisualRenderSource = mockSource({ model: mockVisualModelViews(), sessionId: "first" });
    const { container, viewport } = await mockAttached(source);
    const loadService: VisualLoadService = container.get(VisualLoadService);

    mockLoadedVisual(
      loadService,
      mockSelectedVisual({ dependencies: { motions: [], textures: [mockTextureDependency({ submeshIndex: 0 })] } }),
      "first"
    );
    mockIpcCommands({
      [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [
        {
          reference: mockTextureDependency().reference,
          state: {
            isExpanded: true,
            height: 4,
            kind: ERenderTextureState.LOADED,
            layout: "DXT5",
            levels: 1,
            width: 4,
          },
          group: ERenderTextureGroup.SURFACES,
        },
      ],
    });

    // A ready report of the model shown before, still in the channel, describes nothing.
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

    expect(listMockInvokeCalls(ERenderCommand.DESCRIBE_TEXTURE_LOADS)).toHaveLength(1);
    expect(loadService.textureStatuses.get(0)?.state).toBe(EVisualTextureState.DECODED);

    viewport.dispose();
  });
});
