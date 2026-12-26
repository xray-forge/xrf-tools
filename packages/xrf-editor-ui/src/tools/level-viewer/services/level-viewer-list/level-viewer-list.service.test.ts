import { beforeEach, describe, expect, it } from "@jest/globals";
import { EventBus, WireEvent } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { LevelEntry } from "@xrf/ipc/types/xrf-level-source";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";

import { createRoots } from "@/core/assets/lib/roots";
import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { EToolId } from "@/core/routing/tool";
import { mockInjectedService, mockToolScope } from "@/fixtures/utils/container";
import { LevelViewerListService } from "@/tools/level-viewer/services/level-viewer-list";

const ROOTS: XrayRoots = createRoots(["C:\\game\\db"]);

function mockEntry(name: string, hasGeometry: boolean = true): LevelEntry {
  return { hasGeometry, logicalPath: `levels\\${name}`, name };
}

describe("LevelViewerListService", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("applies its mobx annotations", () => {
    const { service } = mockInjectedService(LevelViewerListService);

    expect(isComputedProp(service, "drawable")).toBe(true);
  });

  it("lists what the roots hold", async () => {
    const { service } = mockInjectedService(LevelViewerListService);

    mockIpcCommands({ [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton"), mockEntry("jupiter")] });

    await service.list(ROOTS);

    expect(service.levels.value?.map((it: LevelEntry) => it.name)).toEqual(["zaton", "jupiter"]);
  });

  // A level without render geometry opens and draws nothing.
  it("separates the levels there is something to draw for", async () => {
    const { service } = mockInjectedService(LevelViewerListService);

    mockIpcCommands({ [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton"), mockEntry("lmaps", false)] });

    await service.list(ROOTS);

    expect(service.drawable.map((it: LevelEntry) => it.name)).toEqual(["zaton"]);
  });

  it("forgets a listing when asked", async () => {
    const { service } = mockInjectedService(LevelViewerListService);

    mockIpcCommands({ [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton")] });

    await service.list(ROOTS);
    service.reset();

    expect(service.levels.value).toBeNull();
    expect(service.drawable).toEqual([]);
  });

  it("records a failure as state and says it from the viewer, rather than throwing it at the caller", async () => {
    const { container, service } = mockInjectedService(LevelViewerListService, mockToolScope(EToolId.LEVEL_VIEWER));
    const raised: Array<INotificationPayload> = [];

    container
      .get(EventBus)
      .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
        raised.push(event.payload as INotificationPayload)
      );
    mockIpcCommands({
      [ELevelsCommand.LIST_LEVELS]: () => {
        throw new Error("no roots are mounted");
      },
    });

    await service.list(ROOTS);

    expect(service.levels.value).toBeNull();
    expect(service.levels.error?.message).toBe("no roots are mounted");
    expect(raised).toEqual([
      expect.objectContaining({
        severity: ENotificationSeverity.ERROR,
        source: EToolId.LEVEL_VIEWER,
        title: "Could not list the levels",
      }),
    ]);
  });

  it("forgets the levels listed before a listing that fails", async () => {
    const { service } = mockInjectedService(LevelViewerListService);

    mockIpcCommands({ [ELevelsCommand.LIST_LEVELS]: [mockEntry("zaton")] });
    await service.list(ROOTS);
    mockIpcCommands({
      [ELevelsCommand.LIST_LEVELS]: () => {
        throw new Error("no roots are mounted");
      },
    });
    await service.list(ROOTS);

    expect(service.drawable).toEqual([]);
  });
});
