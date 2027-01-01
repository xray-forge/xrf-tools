import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { save } from "@tauri-apps/plugin-dialog";
import { waitFor } from "@testing-library/react";
import { Container, EventBus, WireEvent } from "@wirestate/core";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { MapAnnotationsWriteOutcome } from "@xrf/ipc/types/xrf-editor-levels";
import { ELevelObjectKind } from "@xrf/ipc/types/xrf-level-presentation";
import { UnreadableLevelFile } from "@xrf/ipc/types/xrf-level-source";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";

import { mockLevelViewContainer } from "@/core/level/fixtures/level-container";
import { ILevelHelperOptions } from "@/core/level/lib/objects/level-helper-options";
import { LevelViewService } from "@/core/level/services/level-view";
import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { EToolId } from "@/core/routing/tool";
import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { mockToolScope } from "@/fixtures/utils/container";
import { ILevelCapture } from "@/tools/level-viewer/lib/capture/level-captured";
import {
  DEFAULT_LEVEL_MAP_ANNOTATIONS,
  toLevelMapAnnotationsWith,
} from "@/tools/level-viewer/lib/map/level-map-annotations";
import { DEFAULT_LEVEL_MAP_EXPORT } from "@/tools/level-viewer/lib/map/level-map-export";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";

const PATH: string = "appdata/level-viewer/screenshots/map_zaton-20261021-101500.png";

function mockMapCapture(url: string = "blob:map"): ILevelCapture {
  return {
    area: { minX: -600, minZ: -615, maxX: 600, maxZ: 585 },
    image: { height: 2048, name: "map_zaton-20261021-101500.png", path: PATH, size: 4096, url, width: 2048 },
  };
}

function mockResult(raised: Array<INotificationPayload> = []): LevelViewerCaptureResultService {
  return mockResultContainer(raised).get(LevelViewerCaptureResultService);
}

function mockResultContainer(raised: Array<INotificationPayload> = []): Container {
  const { container } = mockLevelViewContainer([
    ...mockToolScope(EToolId.LEVEL_VIEWER),
    LevelViewerCaptureResultService,
  ]);

  jest.spyOn(LevelViewerCaptureResultService.prototype, "sessionId", "get").mockReturnValue("session");
  container
    .get(EventBus)
    .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
      raised.push(event.payload as INotificationPayload)
    );

  return container;
}

function mockAnnotations(unreadable: Array<UnreadableLevelFile> = []): SessionSnapshot<MapAnnotationsWriteOutcome> {
  return mockSessionSnapshot({ svg: "<svg/>", unreadable }, "session");
}

beforeEach(() => {
  URL.createObjectURL = jest.fn(() => "blob:annotations");
  URL.revokeObjectURL = jest.fn();
  mockIpcCommands({ [ELevelsCommand.WRITE_MAP_ANNOTATIONS]: mockAnnotations() });
});

afterEach(() => {
  jest.restoreAllMocks();
});

describe("LevelViewerCaptureResultService", () => {
  it("draws the map's annotations over the ground it covers, and again when what is drawn changes", async () => {
    const service: LevelViewerCaptureResultService = mockResult();
    const asked: Array<Record<string, unknown>> = [];

    mockIpcCommands({
      [ELevelsCommand.WRITE_MAP_ANNOTATIONS]: ({ request }) => {
        asked.push(request);

        return mockAnnotations();
      },
    });

    service.show(mockMapCapture());
    await service.drawAnnotations();

    expect(asked[0]).toEqual({
      path: PATH,
      area: { minX: -600, minZ: -615, maxX: 600, maxZ: 585 },
      kinds: [],
      isLabelled: false,
    });
    expect(service.annotationsUrl).toBe("blob:annotations");

    service.setMapAnnotations({ kinds: [ELevelObjectKind.GRAPH_POINTS], isLabelled: true });
    await service.drawAnnotations();

    expect(asked.at(-1)).toMatchObject({ kinds: [ELevelObjectKind.GRAPH_POINTS], isLabelled: true });
  });

  it("writes the annotations in the order drawn and exports once the last is written, the capture held meanwhile", async () => {
    const service: LevelViewerCaptureResultService = mockResult();
    const events: Array<string> = [];
    const firstWrite: { finish: () => void } = { finish: () => undefined };

    jest.mocked(save).mockResolvedValueOnce("C:/out/map_zaton.dds");
    mockIpcCommands({
      [ELevelsCommand.WRITE_MAP_ANNOTATIONS]: ({ request }) => {
        events.push(`write ${request.kinds.length}`);

        return request.kinds.length
          ? mockAnnotations()
          : new Promise((resolve: (value: SessionSnapshot<MapAnnotationsWriteOutcome>) => void) => {
              firstWrite.finish = () => {
                events.push("written 0");
                resolve(mockAnnotations());
              };
            });
      },
      [ELevelsCommand.EXPORT_MAP]: () => {
        events.push("export");

        return { height: 2048, width: 2048 };
      },
    });

    service.show(mockMapCapture());
    void service.drawAnnotations();
    service.setMapAnnotations({ kinds: [ELevelObjectKind.GRAPH_POINTS], isLabelled: false });

    const exporting: Promise<void> = service.exportAs() as unknown as Promise<void>;

    await waitFor(() => expect(service.isExporting).toBe(true));
    service.back();

    expect(service.captured).not.toBeNull();

    firstWrite.finish();
    await exporting;

    expect(events).toEqual(["write 0", "written 0", "write 1", "export"]);
    expect(service.exported.value).toBe("C:/out/map_zaton.dds");
  });

  it("warns once a map of each level file that does not read, whose objects it lacks", async () => {
    const raised: Array<INotificationPayload> = [];
    const service: LevelViewerCaptureResultService = mockResult(raised);
    const fog: UnreadableLevelFile = { name: "level.fog_vol", reason: "level.fog_vol ends early" };
    const sounds: UnreadableLevelFile = { name: "level.snd_static", reason: "level.snd_static ends early" };

    async function draw(unreadable: Array<UnreadableLevelFile>): Promise<Array<string | undefined>> {
      raised.length = 0;
      mockIpcCommands({ [ELevelsCommand.WRITE_MAP_ANNOTATIONS]: mockAnnotations(unreadable) });
      await service.drawAnnotations();

      return raised.map(({ details }) => details);
    }

    service.show(mockMapCapture());

    expect(await draw([fog])).toEqual([fog.reason]);
    expect(raised[0]).toMatchObject({
      severity: ENotificationSeverity.WARNING,
      source: EToolId.LEVEL_VIEWER,
      title: "The map lacks some annotations",
    });
    expect(await draw([fog, sounds])).toEqual([sounds.reason]);
    expect(await draw([fog, sounds])).toEqual([]);

    service.show(mockMapCapture());

    expect(await draw([fog])).toEqual([fog.reason]);
  });

  it("says why an action failed from the viewer, keeping the capture", async () => {
    const raised: Array<INotificationPayload> = [];
    const service: LevelViewerCaptureResultService = mockResult(raised);

    jest.spyOn(service.log, "error").mockImplementation(() => undefined);
    mockIpcCommands({
      [ELevelsCommand.DELETE_SCREENSHOT]: () => {
        throw new Error("the file is open elsewhere");
      },
    });

    service.show(mockMapCapture());
    await service.remove();

    expect(service.captured).not.toBeNull();
    expect(raised).toEqual([
      expect.objectContaining({
        details: `${PATH}\nthe file is open elsewhere`,
        severity: ENotificationSeverity.ERROR,
        source: EToolId.LEVEL_VIEWER,
        title: "Could not delete the capture",
      }),
    ]);
  });

  it("lets the picture it replaces go, with the export written of it", async () => {
    const service: LevelViewerCaptureResultService = mockResult();

    jest.mocked(save).mockResolvedValueOnce("C:/out/map_zaton.dds");
    mockIpcCommands({ [ELevelsCommand.EXPORT_MAP]: { height: 2048, width: 2048 } });

    service.show(mockMapCapture("blob:first"));
    await service.exportAs();
    expect(service.exported.value).toBe("C:/out/map_zaton.dds");

    service.show(mockMapCapture("blob:second"));

    expect(URL.revokeObjectURL).toHaveBeenCalledWith("blob:first");
    expect(service.exported.value).toBeNull();
  });

  it("puts every export setting back for a dialog opened afresh, the annotations bare while the view has no helpers", () => {
    const service: LevelViewerCaptureResultService = mockResult();

    service.show(mockMapCapture());
    service.setMapExport({ longSide: 1024 });
    service.setMapAnnotations({ kinds: [ELevelObjectKind.GRAPH_POINTS], isLabelled: true });
    service.reset();

    expect(service.captured).toBeNull();
    expect(service.mapExport).toEqual(DEFAULT_LEVEL_MAP_EXPORT);
    expect(service.mapAnnotations).toEqual(DEFAULT_LEVEL_MAP_ANNOTATIONS);
  });

  it("opens the annotations on the view's helper choices, changing nothing of the view's", () => {
    const container: Container = mockResultContainer();
    const service: LevelViewerCaptureResultService = container.get(LevelViewerCaptureResultService);
    const view: LevelViewService = container.get(LevelViewService);

    view.toggleHelpers();
    view.setHelperKinds({ isOn: true, kinds: [ELevelObjectKind.LIGHTS] });

    const helpers: ILevelHelperOptions = view.helpers;

    service.reset();
    service.setMapAnnotations(
      toLevelMapAnnotationsWith(service.mapAnnotations, { isShown: true, kinds: [ELevelObjectKind.GRAPH_POINTS] })
    );

    expect(service.mapAnnotations.kinds).toEqual([
      ELevelObjectKind.SMART_TERRAINS,
      ELevelObjectKind.RESTRICTORS,
      ELevelObjectKind.ANOMALIES,
      ELevelObjectKind.LEVEL_CHANGERS,
      ELevelObjectKind.CLIMBABLES,
      ELevelObjectKind.PATROLS,
      ELevelObjectKind.GRAPH_POINTS,
      ELevelObjectKind.LIGHTS,
    ]);
    expect(view.helpers).toBe(helpers);
  });
});
