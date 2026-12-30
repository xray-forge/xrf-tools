import { beforeEach, describe, expect, it } from "@jest/globals";
import { isComputedProp, isObservableProp } from "@wirestate/mobx";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { SelectedVisualDescription } from "@xrf/ipc/types/xrf-editor-visuals";

import {
  mockPackedSubmesh,
  mockSelectedObject,
  mockSelectedVisual,
  mockVisualBone,
  MockVisualBuffer,
  mockVisualDescription,
  mockVisualTransform,
} from "@/core/visuals/fixtures/visual.mocks";
import { describeVisualSource } from "@/core/visuals/lib/visual-source";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualMotionService } from "@/core/visuals/services/visual-motion";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { deferred } from "@/fixtures/utils/promise";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";

function mockOpenableVisual(path: string = "C:\\gamedata\\wpn_ak74.ogf"): {
  selected: SelectedVisualDescription;
} {
  const buffer: MockVisualBuffer = new MockVisualBuffer();
  const submesh = mockPackedSubmesh(buffer);

  return {
    selected: mockSelectedVisual({
      source: { kind: EAssetSource.FILE, path },
      description: mockVisualDescription({ submeshes: [submesh], bufferLength: buffer.byteLength }),
    }),
  };
}

describe("VisualsService observability", () => {
  it("applies its mobx annotations", () => {
    // Missing observable annotations would pass every other test here and break only in the running app.
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    expect(isComputedProp(service, "visual")).toBe(true);
    expect(isObservableProp(service, "highlightedBone")).toBe(true);
    expect(isObservableProp(service, "hiddenBones")).toBe(true);
    expect(isComputedProp(service, "selected")).toBe(true);
    expect(isComputedProp(service, "bones")).toBe(true);
    expect(isComputedProp(service, "sourceLabel")).toBe(true);
    expect(isComputedProp(service, "highlightedJoint")).toBe(true);
    expect(isComputedProp(service, "hiddenBoneIndices")).toBe(true);
    expect(isComputedProp(service, "addonBones")).toBe(true);
    expect(isComputedProp(service, "object")).toBe(true);
  });
});

describe("VisualsService objects", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("describes what an open SDK object holds, and nothing for a compiled model", async () => {
    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse((parameters?: Record<string, unknown>) => {
        const source: AssetSource = (parameters as { source: AssetSource }).source;

        return describeVisualSource(source).endsWith(".object")
          ? mockSelectedVisual({ source, object: mockSelectedObject() })
          : mockSelectedVisual({ source });
      }),
    });

    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await service.openFile("C:\\rawdata\\crate.object");

    expect(service.object?.surfaces[0]?.compilerShader).toBe("default");
    expect(service.sourceLabel).toBe("C:\\rawdata\\crate.object");

    await service.openFile("C:\\gamedata\\meshes\\wpn_ak74.ogf");

    expect(service.object).toBeNull();
  });
});

describe("VisualsService bone highlight", () => {
  function mockSkeletalVisual(): { selected: SelectedVisualDescription } {
    const buffer: MockVisualBuffer = new MockVisualBuffer();
    const submesh = mockPackedSubmesh(buffer);

    return {
      selected: mockSelectedVisual({
        description: mockVisualDescription({
          submeshes: [submesh],
          bufferLength: buffer.byteLength,
          bones: [
            mockVisualBone({ name: "wpn_body", bindTransform: mockVisualTransform({ x: 1, y: 2, z: 3 }) }),
            mockVisualBone({ name: "wpn_scope", parent: "wpn_body", parentIndex: 0 }),
          ],
        }),
      }),
    };
  }

  async function openSkeletal(service: VisualsService): Promise<void> {
    const { selected } = mockSkeletalVisual();

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
    });

    await service.openFile("C:\\gamedata\\wpn_ak74.ogf");
  }

  it("resolves the selected bone to where it sits", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openSkeletal(service);
    service.highlightBone("wpn_body");

    expect(service.highlightedJoint).toEqual([1, 2, 3]);
  });

  it("has nowhere to mark for a bone the file never placed", async () => {
    // A bone whose parents do not reach a root has no position, and the origin would be a wrong one.
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openSkeletal(service);
    service.highlightBone("wpn_scope");

    expect(service.highlightedJoint).toBeNull();
  });

  it("forgets a selection the next model does not have, without being told to", async () => {
    // The name is looked up in the open model, so a stale one matches nothing.
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openSkeletal(service);
    service.highlightBone("wpn_body");

    const { selected } = mockOpenableVisual("C:\\gamedata\\other.ogf");

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
    });

    await service.openFile("C:\\gamedata\\other.ogf");

    expect(service.highlightedBone).toBe("wpn_body");
    expect(service.highlightedJoint).toBeNull();
  });
});

describe("VisualsService bone visibility", () => {
  function mockWeaponVisual(): { selected: SelectedVisualDescription } {
    const buffer: MockVisualBuffer = new MockVisualBuffer();
    const submesh = mockPackedSubmesh(buffer);

    return {
      selected: mockSelectedVisual({
        description: mockVisualDescription({
          submeshes: [submesh],
          bufferLength: buffer.byteLength,
          bones: [
            mockVisualBone({ name: "wpn_body" }),
            mockVisualBone({ name: "wpn_scope", parent: "wpn_body", parentIndex: 0 }),
            mockVisualBone({ name: "wpn_scope_lens", parent: "wpn_scope", parentIndex: 1 }),
            mockVisualBone({ name: "wpn_silencer", parent: "wpn_body", parentIndex: 0 }),
          ],
        }),
      }),
    };
  }

  async function openWeapon(service: VisualsService): Promise<void> {
    const { selected } = mockWeaponVisual();

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
    });

    await service.openFile("C:\\gamedata\\wpn_ak74.ogf");
  }

  it("names the addon bones the open visual carries", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openWeapon(service);

    expect(service.addonBones).toEqual(["wpn_scope", "wpn_silencer"]);
  });

  it("hides a bone and everything parented to it, then brings it back", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openWeapon(service);
    service.toggleBoneVisibility("wpn_scope");

    // The lens hangs off the scope, and the engine hides bones recursively.
    expect(service.hiddenBoneIndices).toEqual(new Set([1, 2]));

    service.toggleBoneVisibility("wpn_scope");

    expect(service.hiddenBones.size).toBe(0);
    expect(service.hiddenBoneIndices).toEqual(new Set());
  });

  it("shows every bone again at once", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openWeapon(service);
    service.toggleBoneVisibility("wpn_scope");
    service.toggleBoneVisibility("wpn_silencer");

    expect(service.hiddenBoneIndices).toEqual(new Set([1, 2, 3]));

    service.showAllBones();

    expect(service.hiddenBoneIndices).toEqual(new Set());
  });

  it("opens the next model with only the bones hidden it was asked to open without", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    await openWeapon(service);
    service.toggleBoneVisibility("wpn_scope");
    await service.openAsset("meshes\\wpn_ak74.ogf", [], new Set(["wpn_silencer"]));

    expect(service.hiddenBoneIndices).toEqual(new Set([3]));

    await service.retry();
    expect(service.hiddenBoneIndices).toEqual(new Set([3]));

    await openWeapon(service);
    expect(service.hiddenBones.size).toBe(0);
  });
});

describe("VisualsService opening", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("builds views from the description", async () => {
    const { selected } = mockOpenableVisual();
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
    });

    await service.openFile("C:\\gamedata\\wpn_ak74.ogf");

    expect(service.visual.value?.views.submeshes).toHaveLength(1);
    expect(service.visual.error).toBeNull();
    expect(service.sourceLabel).toBe("C:\\gamedata\\wpn_ak74.ogf");
  });

  it("reports a failed open without leaving a stale model on screen", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(() => {
        throw new Error("not an ogf file");
      }),
    });

    await service.openFile("C:\\gamedata\\broken.ogf");

    expect(service.visual.value).toBeNull();
    expect(service.visual.error?.message).toBe("not an ogf file");
    expect(service.visual.isLoading).toBe(false);
  });

  it("restores whatever the backend still has selected", async () => {
    // A reload provisions the service again, while the backend keeps the selection.
    const { selected } = mockOpenableVisual("C:\\gamedata\\stalker.ogf");
    const { container, service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    mockIpcCommands({
      [EVisualsCommand.RESTORE_MODEL]: mockSessionResponse(selected),
    });

    await service.onProvision();

    expect(container.get(VisualLoadService).selection.isRestored).toBe(true);
    expect(service.sourceLabel).toBe("C:\\gamedata\\stalker.ogf");
  });

  it("becomes ready with nothing open when the backend has no selection", async () => {
    const { container, service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    mockIpcCommands({ [EVisualsCommand.RESTORE_MODEL]: mockSessionResponse(null) });

    await service.onProvision();

    expect(container.get(VisualLoadService).selection.isRestored).toBe(true);
    expect(service.visual.value).toBeNull();
  });

  it("discards a visual the user has moved past", async () => {
    // The first open answers last, which would show its model under the second one's name.
    const first = mockOpenableVisual("C:\\gamedata\\first.ogf");
    const second = mockOpenableVisual("C:\\gamedata\\second.ogf");
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    const pendingFirst = deferred<void>();

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(async (parameters?: Record<string, unknown>) => {
        const source: AssetSource = (parameters as { source: AssetSource }).source;

        if (describeVisualSource(source) !== describeVisualSource(first.selected.source)) {
          return second.selected;
        }

        await pendingFirst.promise;

        return first.selected;
      }),
    });

    const opening: Promise<void> = service.openFile("C:\\gamedata\\first.ogf");

    await service.openFile("C:\\gamedata\\second.ogf");

    pendingFirst.resolve();
    await opening;

    expect(service.sourceLabel).toBe("C:\\gamedata\\second.ogf");
  });

  it("opens the same source again when the failed attempt is retried", async () => {
    // A single-model session has no row to open again, so the retry repeats the request.
    const { selected } = mockOpenableVisual("C:\\gamedata\\meshes\\stalker.ogf");
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    const opened: Array<Record<string, unknown>> = [];

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse((parameters?: Record<string, unknown>) => {
        opened.push(parameters ?? {});

        if (opened.length === 1) {
          throw new Error("file was removed after listing");
        }

        return selected;
      }),
    });

    await service.openAsset("meshes\\stalker.ogf", ["C:\\gamedata"]);

    expect(service.visual.error?.message).toBe("file was removed after listing");

    await service.retry();

    expect(service.visual.error).toBeNull();
    expect(service.visual.value?.views.submeshes).toHaveLength(1);
    expect(opened).toHaveLength(2);
    expect(opened[1]).toEqual({ ...opened[0], sessionId: expect.any(String) });
    expect(opened[1]?.sessionId).not.toBe(opened[0]?.sessionId);
  });

  it("has nothing to retry before anything has been opened", async () => {
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    let openCalls: number = 0;

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: () => {
        openCalls += 1;

        throw new Error("Nothing was meant to open");
      },
    });

    await service.retry();

    expect(openCalls).toBe(0);
    expect(service.visual.value).toBeNull();
    expect(service.visual.error).toBeNull();
  });

  it("clears the model when closed", async () => {
    const { selected } = mockOpenableVisual();
    const { service } = mockInjectedService(VisualsService, [VisualLoadService, VisualMotionService]);

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(selected),
    });

    await service.openFile("C:\\gamedata\\wpn_ak74.ogf");
    await service.close();

    expect(service.visual.value).toBeNull();
    expect(service.sourceLabel).toBeNull();
  });
});
