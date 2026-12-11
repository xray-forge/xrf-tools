import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { reaction } from "@wirestate/mobx";
import { EExternsCommand } from "@xrf/ipc/commands/externs";
import { mockInvoke, mockIpcCommands } from "@xrf/ipc/testing";
import { ExternsProject } from "@xrf/ipc/types/xrf-externs";

import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { mockExportsProject } from "@/tools/exports-explorer/fixtures/exports.mocks";

import { ExportsService } from "./exports.service";

const PROJECT: ExternsProject = mockExportsProject();

describe("ExportsService", () => {
  beforeEach(() => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionResponse(null),
      [EExternsCommand.OPEN_PROJECT]: mockSessionResponse(PROJECT),
      [EExternsCommand.CLOSE_PROJECT]: undefined,
    });
  });

  it("restores an existing backend session", async () => {
    mockIpcCommands({ [EExternsCommand.RESTORE_PROJECT]: mockSessionResponse(PROJECT) });

    const service = mockInjectedService(ExportsService).service;

    await service.onProvision();

    expect(service.project.isRestored).toBe(true);
    expect(service.project.value).toEqual(PROJECT);
    expect(mockInvoke).not.toHaveBeenCalledWith(EExternsCommand.OPEN_PROJECT, expect.anything());
  });

  it("does not open a project when no retained session exists", async () => {
    const service = mockInjectedService(ExportsService).service;

    await service.onProvision();

    expect(service.project.isRestored).toBe(true);
    expect(service.project.value).toBeNull();
    expect(mockInvoke).toHaveBeenCalledTimes(1);
    // The restore names the tool's scope, which the backend lists its openings by.
    expect(mockInvoke).toHaveBeenCalledWith(EExternsCommand.RESTORE_PROJECT, {
      tool: "shell",
    });
  });

  it("recovers from a failed session lookup", async () => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionResponse(() => {
        throw new Error("backend unavailable");
      }),
    });

    const service = mockInjectedService(ExportsService).service;

    await service.onProvision();

    expect(service.project.isRestored).toBe(true);
    expect(service.project.isLoading).toBe(false);
    expect(service.project.error).toEqual(new Error("backend unavailable"));
  });

  it("opens only the explicitly provided project", async () => {
    const service = mockInjectedService(ExportsService).service;

    await service.onProvision();
    await service.open("C:\\chosen\\xrf");

    expect(mockInvoke).toHaveBeenCalledWith(EExternsCommand.OPEN_PROJECT, {
      sessionId: expect.any(String),
      projectPath: "C:\\chosen\\xrf",
    });
    expect(service.project.value).toEqual(PROJECT);
  });

  it("retains projected data and reports refresh status when a replacement fails", async () => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionResponse(PROJECT),
      [EExternsCommand.OPEN_PROJECT]: mockSessionResponse(() => {
        throw new Error("parse failed");
      }),
    });

    const service = mockInjectedService(ExportsService).service;

    await service.onProvision();

    const projectChanged = jest.fn();
    const loadingChanges: Array<boolean> = [];
    const stopProject = reaction(() => service.project.value, projectChanged);
    const stopLoading = reaction(
      () => service.project.isLoading,
      (loading) => loadingChanges.push(loading)
    );

    try {
      await service.refresh();

      expect(service.project.value).toBe(PROJECT);
      expect(projectChanged).not.toHaveBeenCalled();
      expect(loadingChanges).toEqual([true, false]);
      expect(service.project.error).toEqual(new Error("parse failed"));
    } finally {
      stopProject();
      stopLoading();
    }
  });

  it("forgets the manifest of a project it closes", async () => {
    const service = mockInjectedService(ExportsService).service;

    await service.open("C:\\chosen\\xrf");
    await service.exportManifest("C:\\out\\extern.json");

    expect(service.manifest.value).toBe("C:\\out\\extern.json");

    await service.close();

    expect(service.project.value).toBeNull();
    expect(service.manifest.state.isIdle).toBe(true);
    expect(service.manifest.value).toBeNull();
  });

  it("keeps the project when close fails", async () => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionResponse(PROJECT),
      [EExternsCommand.CLOSE_PROJECT]: () => {
        throw new Error("project is busy");
      },
    });

    const service = mockInjectedService(ExportsService).service;

    await service.onProvision();

    await service.close();

    expect(service.project.value).toEqual(PROJECT);
    expect(service.project.isLoading).toBe(false);
  });
});
