import { beforeEach, describe, expect, it } from "@jest/globals";
import { EventBus, WireEvent } from "@wirestate/core";
import { EXraySpawnCommand } from "@xrf/ipc/commands/xray-spawn";
import { mockIpcCommands } from "@xrf/ipc/testing";

import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { EToolId } from "@/core/routing/tool";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { IInjectedServiceMockDescriptor, mockInjectedService, mockToolScope } from "@/fixtures/utils/container";
import { mockSpawnSession } from "@/tools/xray-spawn-editor/fixtures/spawn.mocks";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

interface IWatchedService {
  service: SpawnEditorService;
  raised: Array<INotificationPayload>;
}

function watchNotifications(): IWatchedService {
  const { container, service }: IInjectedServiceMockDescriptor<SpawnEditorService> = mockInjectedService(
    SpawnEditorService,
    mockToolScope(EToolId.XRAY_SPAWN_EDITOR)
  );
  const raised: Array<INotificationPayload> = [];

  container
    .get(EventBus)
    .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
      raised.push(event.payload as INotificationPayload)
    );

  return { raised, service };
}

describe("SpawnEditorService notifications", () => {
  beforeEach(() => {
    mockIpcCommands({});
  });

  it("reports a written save", async () => {
    const { raised, service }: IWatchedService = watchNotifications();

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession()) });
    await service.open("source.spawn");

    await service.saveFile("C:\\out\\all.spawn", true);

    expect(raised).toHaveLength(1);
    expect(raised[0].severity).toBe(ENotificationSeverity.SUCCESS);
    // The source is the tool, not the group the spawn tools share.
    expect(raised[0].source).toBe(EToolId.XRAY_SPAWN_EDITOR);
    expect(raised[0].details).toContain("C:\\out\\all.spawn");
  });

  it("reports a save the backend refused", async () => {
    const { raised, service }: IWatchedService = watchNotifications();

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession()) });
    await service.open("source.spawn");

    mockIpcCommands({
      [EXraySpawnCommand.SAVE_FILE]: () => {
        throw new Error("destination is read only");
      },
    });

    await service.saveFile("C:\\out\\all.spawn", true);

    // The operation keeps the failure, so the toolbar can show it.
    expect(service.operation.isLoading).toBe(false);
    expect(String(service.operation.error)).toContain("read only");
    expect(raised).toHaveLength(1);
    expect(raised[0].severity).toBe(ENotificationSeverity.ERROR);
  });

  it("reports a written export", async () => {
    const { raised, service }: IWatchedService = watchNotifications();

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession()) });
    await service.open("source.spawn");

    await service.saveUnpackedDirectory("C:\\out\\unpacked", true);

    expect(raised).toHaveLength(1);
    expect(raised[0].severity).toBe(ENotificationSeverity.SUCCESS);
    expect(raised[0].details).toContain("C:\\out\\unpacked");
  });

  it("reports an export the backend refused", async () => {
    const { raised, service }: IWatchedService = watchNotifications();

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession()) });
    await service.open("source.spawn");

    mockIpcCommands({
      [EXraySpawnCommand.SAVE_UNPACKED_DIRECTORY]: () => {
        throw new Error("no such directory");
      },
    });

    await service.saveUnpackedDirectory("C:\\out\\unpacked", true);

    expect(raised).toHaveLength(1);
    expect(raised[0].severity).toBe(ENotificationSeverity.ERROR);
    expect(raised[0].details).toContain("no such directory");
  });

  it("reports a spawn file that could not be opened", async () => {
    const { raised, service }: IWatchedService = watchNotifications();

    mockIpcCommands({
      [EXraySpawnCommand.OPEN_FILE]: () => {
        throw new Error("not a spawn file");
      },
    });

    await service.open("C:\\game\\all.spawn");

    expect(service.isOpen).toBe(false);
    expect(service.path).toBeNull();
    expect(raised).toHaveLength(1);
    expect(raised[0].severity).toBe(ENotificationSeverity.ERROR);
    expect(raised[0].details).toContain("not a spawn file");
  });

  it("becomes ready even when the session restore fails", async () => {
    const { service }: IWatchedService = watchNotifications();

    mockIpcCommands({
      [EXraySpawnCommand.RESTORE_FILE]: () => {
        throw new Error("backend is gone");
      },
    });

    await service.onProvision();

    // Otherwise the editor would show a spinner with no way back to the open form.
    expect(service.file.isRestored).toBe(true);
    expect(service.isOpen).toBe(false);
  });

  it("says nothing about a file that opened", async () => {
    const { raised, service }: IWatchedService = watchNotifications();

    mockIpcCommands({
      [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession()),
    });

    await service.open("C:\\game\\all.spawn");

    expect(service.isOpen).toBe(true);
    expect(service.path).toBe("C:\\game\\all.spawn");
    expect(raised).toHaveLength(0);
  });
});
