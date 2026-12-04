import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { EventBus, WireEvent } from "@wirestate/core";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { SESSION_CHANGE_EVENT } from "@xrf/ipc/session";
import {
  listMockInvokeCalls,
  MockChannel,
  mockInvoke,
  mockIpcCommands,
  resetMockChannels,
  resetMockInvoke,
} from "@xrf/ipc/testing";
import { SessionChange } from "@xrf/ipc/types/xrf-app-core";
import { EXrayEngineChoice } from "@xrf/ipc/types/xrf-engine-target";
import { LEVEL_GEOMETRY_PART, LEVEL_MAP_PART } from "@xrf/ipc/types/xrf-level-source";
import {
  ERenderLevelHit,
  ERenderTextureFiltering,
  ERenderTextureGroup,
  ERenderViewportEvent,
  RENDER_DEFAULT_TIME_SLICE_BUDGET,
  RenderLevelHit,
} from "@xrf/ipc/types/xrf-renderer";
import {
  EWorldCamera,
  EWorldCameraCommand,
  WorldCamera,
  WorldSurfaceGeometry,
  WorldSurfaceSpan,
} from "@xrf/ipc/types/xrf-world";

import { createRoots } from "@/core/assets/lib/roots";
import {
  emitViewportEvent,
  LEVEL_SCENE,
  LEVEL_VIEWPORT,
  mockAttachedLevelRender,
} from "@/core/level/fixtures/level-render";
import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { ILevelResident } from "@/core/level/lib/render/level-resident";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { DEFAULT_RENDER_GRAPH_SETTINGS } from "@/core/render/lib/settings/device/render-graph-settings";
import { clearLocalStorage } from "@/core/storage";
import { mockSessionResponse, mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { deferred, flush, IDeferred } from "@/fixtures/utils/promise";

const SPAN: WorldSurfaceSpan = { uMax: 2, uMin: 0, vMax: 1, vMin: -1 };

describe("LevelRenderService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
    mockInvoke.mockClear();
    clearLocalStorage();
  });

  it("attaches a native viewport to its window and stands the camera at the level's start", async () => {
    await mockAttachedLevelRender();

    expect(listMockInvokeCalls(ERenderCommand.ATTACH_VIEWPORT)).toEqual([{ events: expect.any(MockChannel) }]);
    expect(listMockInvokeCalls(ERenderCommand.CONFIGURE)).toEqual([
      {
        settings: {
          backend: null,
          frameRate: { isVsync: true, limit: null },
          gpu: null,
          graph: DEFAULT_RENDER_GRAPH_SETTINGS,
          isGpuTimed: false,
          timeSliceBudget: RENDER_DEFAULT_TIME_SLICE_BUDGET,
          textureFiltering: ERenderTextureFiltering.ANISOTROPIC16,
          textureLod: 0,
        },
      },
    ]);

    const camera: WorldCamera = listMockInvokeCalls(ERenderCommand.SET_CAMERA).at(-1)?.camera as WorldCamera;

    expect(listMockInvokeCalls(ERenderCommand.SET_CAMERA).at(-1)?.viewport).toBe(LEVEL_VIEWPORT);
    expect(camera.kind).toBe(EWorldCamera.FLY);
    expect(listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA).at(-1)).toEqual({
      command: { kind: EWorldCameraCommand.RESET },
      viewport: LEVEL_VIEWPORT,
    });
  });

  it("shows the open level in its viewport and reveals it once the renderer has it resident", async () => {
    const { residencyService } = await mockAttachedLevelRender();

    expect(listMockInvokeCalls(ELevelsCommand.SHOW_LEVEL)).toEqual([
      { sessionId: expect.any(String), viewport: LEVEL_VIEWPORT },
    ]);
    expect(residencyService.isRevealed).toBe(false);

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({
        bytes: 10,
        isReady: false,
        scene: LEVEL_SCENE,
        sectors: 1,
        sectorsTotal: 2,
        textures: 0,
        texturesTotal: 3,
      }),
    });
    expect(residencyService.isRevealed).toBe(false);

    // A ready report of the level drawn before it reveals nothing.
    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE - 1 }),
    });
    expect(residencyService.isRevealed).toBe(false);

    mockIpcCommands({
      [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [
        {
          group: ERenderTextureGroup.SURFACES,
          reference: "terrain\\terrain_escape",
          state: { height: 512, isExpanded: false, kind: "loaded", layout: "DXT1", levels: 10, width: 1024 },
        },
        { group: ERenderTextureGroup.SURFACES, reference: "act\\act_none", state: { kind: "missing" } },
      ],
      [ERenderCommand.MEASURE_SURFACES]: [{ drawables: 3, narrowest: SPAN, shaderId: 7, span: SPAN, triangles: 40 }],
    });
    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({
        bytes: 20,
        isReady: true,
        scene: LEVEL_SCENE,
        sectors: 2,
        sectorsTotal: 2,
        textures: 3,
        texturesTotal: 3,
      }),
    });
    expect(residencyService.isRevealed).toBe(true);

    // Counted once everything is resident, so it counts the level whole.
    await waitFor(() => expect(residencyService.resident.isLoading).toBe(false));

    const resident: ILevelResident = residencyService.resident.value as ILevelResident;

    expect(resident.surfaces.get(7)).toEqual({ drawables: 3, narrowest: SPAN, span: SPAN, triangles: 40 });
    expect(resident.textures.uploaded).toBe(2);
    expect(resident.textures.residency.get("terrain\\terrain_escape")?.upload).toBe("1024×512 · DXT1 · 10 levels");
    expect(resident.textures.findings).toEqual([
      {
        group: ERenderTextureGroup.SURFACES,
        reason: "Nothing in the mounted roots answers to it",
        reference: "act\\act_none",
      },
    ]);
  });

  it("describes a resident level once, however its later reports change its counts", async () => {
    const { residencyService } = await mockAttachedLevelRender();

    mockIpcCommands({
      [ERenderCommand.DESCRIBE_FINDINGS]: { models: [], sectors: [], skipped: [] },
      [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [],
      [ERenderCommand.MEASURE_SURFACES]: [],
    });
    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ bytes: 20, isReady: true, scene: LEVEL_SCENE, sectors: 2, sectorsTotal: 2 }),
    });
    await waitFor(() => expect(residencyService.resident.state.isReady).toBe(true));

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ bytes: 30, isReady: true, scene: LEVEL_SCENE, sectors: 2, sectorsTotal: 2 }),
    });
    await flush();

    expect(residencyService.resident.state.isReady).toBe(true);
    expect(listMockInvokeCalls(ERenderCommand.MEASURE_SURFACES)).toHaveLength(1);
  });

  // The backend moves the scene onto a level its session read again, so the page neither shows it again nor stands the
  // camera anew.
  it("reveals a level read again in its session once the scene it streams as is resident", async () => {
    const { container, residencyService } = await mockAttachedLevelRender();
    const load: LevelLoadService = container.get(LevelLoadService);

    jest.spyOn(residencyService.log, "error").mockImplementation(() => undefined);
    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE }),
    });
    expect(residencyService.isRevealed).toBe(true);

    const sessionId: string = load.level.value?.selected.sessionId as string;
    const resets: number = listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA).length;

    mockIpcCommands({
      [ELevelsCommand.RESTORE_LEVEL]: () => mockSessionSnapshot(mockSelectedLevelDescription(), sessionId, 1),
    });
    container.get(EventBus).emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 1,
      root: { kind: "derived" },
      sessionId,
      staleParts: [],
      isViewRenewed: true,
    });
    await waitFor(() => expect(load.level.value?.selected.revision).toBe(1));

    expect(listMockInvokeCalls(ELevelsCommand.SHOW_LEVEL)).toHaveLength(1);
    expect(listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA)).toHaveLength(resets);
    expect(residencyService.isRevealed).toBe(false);

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE }),
    });
    expect(residencyService.isRevealed).toBe(false);

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE + 1 }),
    });
    expect(residencyService.isRevealed).toBe(true);
  });

  it("keeps a level whose map alone moved revealed in the scene it is shown in", async () => {
    const { container, residencyService } = await mockAttachedLevelRender();
    const load: LevelLoadService = container.get(LevelLoadService);

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE }),
    });

    const sessionId: string = load.level.value?.selected.sessionId as string;

    mockIpcCommands({
      [ELevelsCommand.DESCRIBE_LEVEL_MAP]: (args?: Record<string, unknown>) =>
        mockSessionSnapshot(null, args?.sessionId as string, 1),
    });
    container.get(EventBus).emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 1,
      root: { kind: "kept" },
      sessionId,
      staleParts: [LEVEL_MAP_PART],
      isViewRenewed: false,
    });
    await waitFor(() => expect(load.levelMap.snapshot?.revision).toBe(1));

    expect(listMockInvokeCalls(ELevelsCommand.SHOW_LEVEL)).toHaveLength(1);
    expect(residencyService.isRevealed).toBe(true);
  });

  // The backend streams a level afresh on its geometry without reading the level itself again: the viewport waits for
  // the scene it streams as, the camera kept.
  it("waits for the scene a level streams as afresh on its geometry, reading the level itself nowhere again", async () => {
    const { container, residencyService } = await mockAttachedLevelRender();
    const load: LevelLoadService = container.get(LevelLoadService);

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE }),
    });

    const sessionId: string = load.level.value?.selected.sessionId as string;
    const resets: number = listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA).length;

    container.get(EventBus).emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 1,
      root: { kind: "kept" },
      sessionId,
      staleParts: [LEVEL_GEOMETRY_PART],
      isViewRenewed: true,
    });

    expect(residencyService.isRevealed).toBe(false);
    expect(listMockInvokeCalls(ELevelsCommand.SHOW_LEVEL)).toHaveLength(1);
    expect(listMockInvokeCalls(ERenderCommand.COMMAND_CAMERA)).toHaveLength(resets);

    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE + 1 }),
    });

    expect(residencyService.isRevealed).toBe(true);
  });

  // The scene's keys act on it only while it has the keyboard, which leaving it or detaching takes away.
  it("notes whether the scene has the keyboard", async () => {
    const element: HTMLElement = document.createElement("div");
    const { container, nativeViewportService } = await mockAttachedLevelRender(element);
    const levelViewport: LevelViewportService = container.get(LevelViewportService);

    element.dispatchEvent(new FocusEvent("focus"));
    expect(levelViewport.isSceneFocused).toBe(true);

    element.dispatchEvent(new FocusEvent("blur"));
    expect(levelViewport.isSceneFocused).toBe(false);

    element.dispatchEvent(new FocusEvent("focus"));
    nativeViewportService.detach();
    expect(levelViewport.isSceneFocused).toBe(false);
  });

  // A show the renderer refused would otherwise leave the cover spinning over nothing.
  it("states why the viewport could not show the level, until the next show", async () => {
    const { container, nativeViewportService } = await mockAttachedLevelRender();

    jest.spyOn(nativeViewportService.log, "error").mockImplementation(() => undefined);
    mockIpcCommands({ [ELevelsCommand.SHOW_LEVEL]: () => Promise.reject(new Error("The level is closed")) });
    await container.get(LevelLoadService).close();

    await waitFor(() => expect(nativeViewportService.failure).toBe("The level is closed"));

    mockIpcCommands({
      [ELevelsCommand.OPEN_LEVEL]: mockSessionResponse(mockSelectedLevelDescription()),
      [ELevelsCommand.SHOW_LEVEL]: LEVEL_SCENE,
    });
    await container.get(LevelLoadService).open({
      engine: EXrayEngineChoice.VANILLA,
      isDltx: false,
      roots: createRoots(["C:\\game"]),
      source: { kind: "asset", logicalPath: "levels\\zaton" },
    });

    expect(nativeViewportService.failure).toBeNull();
    await waitFor(() => expect(listMockInvokeCalls(ELevelsCommand.SHOW_LEVEL)).toHaveLength(3));
  });

  it("says why the resident level could not be described, and holds it for the panels to say", async () => {
    const { container, residencyService } = await mockAttachedLevelRender();
    const raised: Array<INotificationPayload> = [];

    container
      .get(EventBus)
      .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
        raised.push(event.payload as INotificationPayload)
      );
    jest.spyOn(residencyService.log, "error").mockImplementation(() => undefined);
    mockIpcCommands({
      [ERenderCommand.DESCRIBE_FINDINGS]: () => Promise.reject(new Error("The viewport is gone")),
    });
    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE }),
    });

    expect(residencyService.resident.isLoading).toBe(true);
    await waitFor(() => expect(residencyService.resident.error?.message).toBe("The viewport is gone"));
    expect(raised).toEqual([
      expect.objectContaining({
        details: "The viewport is gone",
        severity: ENotificationSeverity.ERROR,
        title: "Could not describe the resident level",
      }),
    ]);
  });

  // What was asked of a scene names that scene alone: its answer lands on no level opened or streamed since.
  it("drops a description and a pick asked of a scene let go before they answered", async () => {
    const { container, residencyService, picksService } = await mockAttachedLevelRender();
    const load: LevelLoadService = container.get(LevelLoadService);
    const measured: IDeferred<Array<WorldSurfaceGeometry>> = deferred();
    const picked: IDeferred<RenderLevelHit> = deferred();

    mockIpcCommands({
      [ERenderCommand.DESCRIBE_FINDINGS]: { models: [], sectors: [], skipped: [] },
      [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [],
      [ERenderCommand.MEASURE_SURFACES]: () => measured.promise,
      [ERenderCommand.PICK]: () => picked.promise,
    });
    emitViewportEvent({
      kind: ERenderViewportEvent.LOAD,
      report: mockRenderLoadReport({ isReady: true, scene: LEVEL_SCENE, sectors: 2, sectorsTotal: 2 }),
    });
    void picksService.pick({ isThrough: false, point: { x: 10, y: 20 } });
    expect(residencyService.resident.isLoading).toBe(true);

    container.get(EventBus).emit<SessionChange>(SESSION_CHANGE_EVENT, {
      revision: 1,
      root: { kind: "kept" },
      sessionId: load.level.value?.selected.sessionId as string,
      staleParts: [LEVEL_GEOMETRY_PART],
      isViewRenewed: true,
    });
    expect(residencyService.isRevealed).toBe(false);
    expect(residencyService.resident.state.isIdle).toBe(true);

    measured.resolve([{ drawables: 3, narrowest: SPAN, shaderId: 7, span: SPAN, triangles: 40 }]);
    picked.resolve({
      depth: 0,
      isImpostor: false,
      kind: ERenderLevelHit.SURFACE,
      mesh: null,
      place: null,
      point: [0, 0, 0],
      sector: 4,
      shaderId: 0,
    });
    await flush();

    expect(residencyService.resident.value).toBeNull();
    expect(container.get(LevelViewportService).picked).toBeNull();
  });
});
