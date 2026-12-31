import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { EventBus, WireEvent } from "@wirestate/core";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { ELevelsBulkRoute } from "@xrf/ipc/commands/levels-bulk";
import { mockIpcBulkRoutes, mockIpcCommands } from "@xrf/ipc/testing";
import { MapPlanOutcome } from "@xrf/ipc/types/xrf-editor-levels";
import { LevelMapRequest } from "@xrf/ipc/types/xrf-level-map-renderer";
import { LevelMapDescription, SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { Nullable } from "@xrf/types";

import { ILevelViewContainerDescriptor, mockLevelViewContainer } from "@/core/level/fixtures/level-container";
import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { DEFAULT_LEVEL_VIEW_OPTIONS } from "@/core/level/lib/view/level-view-options";
import { LEVEL_WEATHER_NOON } from "@/core/level/lib/weather/level-weather-control";
import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { clearLocalStorage } from "@/core/storage";
import { mockFlow } from "@/fixtures/utils/flow";
import { ELevelMapArea, ELevelMapLook } from "@/tools/level-viewer/lib/map/level-map-capture";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";
import { LevelViewerRecordingService } from "@/tools/level-viewer/services/level-viewer-recording";
import { LevelViewerSnapshotService } from "@/tools/level-viewer/services/level-viewer-snapshot";

const PATH: string = "appdata/level-viewer/screenshots/map_zaton-20261021-101500.png";

const ZATON: SelectedLevelDescription = mockSelectedLevelDescription({
  bounds: {
    boundingBox: { min: { x: -700, y: -20, z: -700 }, max: { x: 700, y: 80, z: 700 } },
    boundingSphere: { center: { x: 0, y: 30, z: 0 }, radius: 990 },
  },
});

const ZATON_MAP: LevelMapDescription = {
  area: { minX: -600, minZ: -615, maxX: 600, maxZ: 585 },
  texture: "map\\map_zaton",
};

const PLANNED: MapPlanOutcome = {
  plan: { width: 2048, height: 2048, metresPerPixel: 1200 / 2048, tiles: 1, supersampling: 2 },
  supersampling: 2,
  supersamplings: [1, 2],
};

async function openPlanned(service: LevelViewerCaptureService): Promise<void> {
  service.open();
  await waitFor(() => expect(service.canCapture).toBe(true));
}

function mockCapture(
  level: Nullable<SelectedLevelDescription> = ZATON,
  levelMap: Nullable<LevelMapDescription> = level ? ZATON_MAP : null
): ILevelViewContainerDescriptor & {
  service: LevelViewerCaptureService;
  result: LevelViewerCaptureResultService;
  raised: Array<INotificationPayload>;
} {
  const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer([
    LevelViewerCaptureResultService,
    LevelViewerCaptureService,
    LevelViewerRecordingService,
    LevelViewerSnapshotService,
  ]);
  const raised: Array<INotificationPayload> = [];

  descriptor.container
    .get(EventBus)
    .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
      raised.push(event.payload as INotificationPayload)
    );
  jest.spyOn(LevelViewerCaptureService.prototype, "level", "get").mockReturnValue(level);
  jest.spyOn(LevelViewerCaptureService.prototype, "levelMap", "get").mockReturnValue(levelMap);

  return {
    ...descriptor,
    raised,
    result: descriptor.container.get(LevelViewerCaptureResultService),
    service: descriptor.container.get(LevelViewerCaptureService),
  };
}

beforeEach(() => {
  clearLocalStorage();
  // Signature and header of a PNG, 2048 by 2048.
  mockIpcBulkRoutes({
    [ELevelsBulkRoute.READ_SCREENSHOT]: Uint8Array.from([
      137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 8, 0, 0, 0, 8, 0,
    ]).buffer,
  });
  mockIpcCommands({ [ELevelsCommand.FIND_SCREENSHOT_PATH]: PATH, [ELevelsCommand.PLAN_MAP]: PLANNED });
  URL.createObjectURL = jest.fn(() => "blob:map");
  URL.revokeObjectURL = jest.fn();
});

afterEach(() => {
  jest.restoreAllMocks();
});

describe("LevelViewerCaptureService", () => {
  it("opens on the level's map, the whole box's heights, and the engine's look", () => {
    const { service } = mockCapture();

    service.open();

    expect(service.isOpen).toBe(true);
    expect(service.mapParameters).toMatchObject({
      area: ELevelMapArea.LEVEL_MAP,
      rect: { minX: -600, minZ: -615, maxX: 600, maxZ: 585 },
      bottom: -20,
      top: 80,
      longSide: 2048,
      look: ELevelMapLook.MAP,
      isSpawned: false,
      supersampling: null,
    });
  });

  it("opens on the level's box, engine space, where it lays no map", () => {
    const { service } = mockCapture(ZATON, null);

    service.open();

    expect(service.mapParameters).toMatchObject({
      area: ELevelMapArea.LEVEL_GEOMETRY,
      rect: { minX: -700, minZ: -700, maxX: 700, maxZ: 700 },
    });
  });

  it("captures under the map weather with the spawned objects hidden, and puts the view back after", async () => {
    const { result, service, captures, view, weather } = mockCapture();
    const capturingDuring: Array<boolean> = [];
    const cutTo = mockFlow(weather, "cutTo", async () => {
      capturingDuring.push(service.isCapturing);
    });
    const release = mockFlow(weather, "release");
    const shownDuring: Array<boolean> = [];
    const captured: Array<LevelMapRequest> = [];

    view.setOptions({ ...DEFAULT_LEVEL_VIEW_OPTIONS, isSpawnedProps: true });
    jest.spyOn(captures, "captureMap").mockImplementation(async (map: LevelMapRequest) => {
      shownDuring.push(view.options.isSpawnedProps);
      captured.push(map);

      return { outcome: "completed", width: 2048, height: 2048 };
    });

    await openPlanned(service);
    await service.capture();

    expect(cutTo).toHaveBeenCalledWith("map");
    expect(capturingDuring).toEqual([true]);
    expect(shownDuring).toEqual([false]);
    expect(captured).toEqual([
      {
        area: { minX: -600, minZ: -615, maxX: 600, maxZ: 585 },
        bottom: -20,
        top: 80,
        longSide: 2048,
        supersampling: null,
        settleFrames: 16,
        isGrassed: false,
      },
    ]);
    expect(view.options.isSpawnedProps).toBe(true);
    expect(release).toHaveBeenCalledTimes(1);
    expect(service.isCapturing).toBe(false);
    expect(result.captured).toMatchObject({
      area: { minX: -600, minZ: -615, maxX: 600, maxZ: 585 },
      image: { path: PATH, width: 2048, height: 2048 },
    });
  });

  it("captures at noon where the game has no map weather, then puts the clock back", async () => {
    const { raised, result, service, captures, weather } = mockCapture();
    const timeDuring: Array<number> = [];

    mockFlow(weather, "cutTo", () => Promise.reject(new Error("no cycle 'map'")));
    mockFlow(weather, "release");
    jest.spyOn(captures, "captureMap").mockImplementation(async () => {
      timeDuring.push(weather.clock.time);

      return { outcome: "completed", width: 2048, height: 2048 };
    });

    weather.clock.seekTo(3600);
    await openPlanned(service);
    await service.capture();

    expect(timeDuring).toEqual([LEVEL_WEATHER_NOON]);
    expect(weather.clock.time).toBe(3600);
    expect(raised.map((it: INotificationPayload) => it.severity)).toEqual([ENotificationSeverity.SUCCESS]);
    expect(result.captured?.image.path).toBe(PATH);
  });

  it("says why a capture failed, shows nothing, and puts the view back", async () => {
    const { raised, result, service, captures, view, weather } = mockCapture();
    const release = mockFlow(weather, "release");

    view.setOptions({ ...DEFAULT_LEVEL_VIEW_OPTIONS, isSpawnedProps: true });
    mockFlow(weather, "cutTo");
    jest.spyOn(captures, "captureMap").mockRejectedValue(new Error("the device was lost"));

    await openPlanned(service);
    await service.capture();

    expect(raised).toEqual([
      expect.objectContaining({
        details: expect.stringContaining("the device was lost"),
        severity: ENotificationSeverity.ERROR,
        title: "Could not capture the level map",
      }),
    ]);
    expect(result.captured).toBeNull();
    expect(service.isCapturing).toBe(false);
    expect(view.options.isSpawnedProps).toBe(true);
    expect(release).toHaveBeenCalledTimes(1);
  });

  it("keeps the parameters and shows no map where the capture was stopped", async () => {
    const { result, service, captures, weather } = mockCapture();

    mockFlow(weather, "cutTo");
    mockFlow(weather, "release");
    jest.spyOn(captures, "captureMap").mockResolvedValue({ outcome: "cancelled", width: 2048, height: 2048 });

    await openPlanned(service);
    await service.capture();

    expect(result.captured).toBeNull();
    expect(service.mapParameters).not.toBeNull();
  });

  it("plans the map again only when its request changes, and offers no capture of what describes none", async () => {
    const { service } = mockCapture();
    const requests: Array<LevelMapRequest> = [];

    mockIpcCommands({
      [ELevelsCommand.PLAN_MAP]: ({ map }: { map: LevelMapRequest }) => {
        requests.push(map);

        return Number(map.bottom) < Number(map.top) ? PLANNED : { ...PLANNED, plan: null };
      },
    });

    await openPlanned(service);
    service.setMapParameters({ isWatered: false, look: ELevelMapLook.CURRENT_VIEW });

    expect(service.canCapture).toBe(true);

    service.setMapParameters({ top: -30 });
    await waitFor(() => expect(service.planned.value?.plan).toBeNull());

    expect(requests).toEqual([
      expect.objectContaining({ bottom: -20, top: 80 }),
      expect.objectContaining({ bottom: -20, top: -30 }),
    ]);
    expect(service.canCapture).toBe(false);
  });

  it("offers no capture until the newest parameters are planned, whatever answers first", async () => {
    const { service } = mockCapture();
    const answers: Map<number, (planned: MapPlanOutcome) => void> = new Map();

    await openPlanned(service);
    mockIpcCommands({
      [ELevelsCommand.PLAN_MAP]: ({ map }: { map: LevelMapRequest }) =>
        new Promise<MapPlanOutcome>((resolve) => answers.set(map.longSide, resolve)),
    });
    service.setMapParameters({ longSide: 1024 });
    service.setMapParameters({ longSide: 4096 });
    await waitFor(() => expect(answers.size).toBe(2));

    expect(service.canCapture).toBe(false);

    answers.get(4096)?.(PLANNED);
    await waitFor(() => expect(service.canCapture).toBe(true));
    answers.get(1024)?.({ ...PLANNED, plan: null });
    await Promise.resolve();

    expect(service.planned.value?.request.longSide).toBe(4096);
    expect(service.canCapture).toBe(true);
  });

  it("offers no capture of parameters whose plan failed", async () => {
    const { raised, service } = mockCapture();

    await openPlanned(service);
    mockIpcCommands({ [ELevelsCommand.PLAN_MAP]: () => Promise.reject(new Error("the backend is gone")) });
    service.setMapParameters({ longSide: 4096 });
    await waitFor(() => expect(raised).toHaveLength(1));

    expect(raised[0].title).toBe("Could not plan the level map");
    expect(service.canCapture).toBe(false);
  });

  it("returns to the default supersampling of a new size", () => {
    const { service } = mockCapture();

    service.open();
    service.setMapParameters({ supersampling: 1 });
    service.setMapParameters({ isGrassed: true });

    expect(service.mapParameters?.supersampling).toBe(1);

    service.setMapParameters({ longSide: 8192 });

    expect(service.mapParameters?.supersampling).toBeNull();
  });

  it("does not open where the level's sectors cover no box to map", () => {
    const { service } = mockCapture({ ...ZATON, bounds: null });

    service.open();

    expect(service.canOpen).toBe(false);
    expect(service.isOpen).toBe(false);
    expect(service.mapParameters).toBeNull();
  });
});
