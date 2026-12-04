import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { listMockInvokeCalls, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { ViewportEvent } from "@xrf/ipc/types/xrf-app-render";
import { ERenderViewportEvent, RenderLoadReport } from "@xrf/ipc/types/xrf-renderer";

import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { mockContainer } from "@/fixtures/utils/container";
import { flush } from "@/fixtures/utils/promise";

/** The scene the mocked renderer draws whatever is shown as. */
const SCENE: number = 4;

function emitLoad(report: Partial<RenderLoadReport>): void {
  getMockViewportEvents().onmessage({
    kind: ERenderViewportEvent.LOAD,
    report: mockRenderLoadReport(report),
  } as ViewportEvent);
}

/** A viewport whose one behavior is the residency, attached and showing a session. */
async function mockShowing(): Promise<{ container: Container; residency: LevelResidencyService }> {
  mockIpcCommands({
    [ERenderCommand.ATTACH_VIEWPORT]: 3,
    [ERenderCommand.DESCRIBE_FINDINGS]: { models: [], sectors: [], skipped: [] },
    [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [],
    [ERenderCommand.MEASURE_SURFACES]: [],
  });

  const container: Container = mockContainer([
    LevelViewportService,
    NativeViewportService,
    LevelResidencyService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (bound: Container) => [bound.get(LevelResidencyService)] },
  ]);
  const residency: LevelResidencyService = container.get(LevelResidencyService);

  container.get(NativeViewportService).attach(document.createElement("div"));
  await flush();

  expect(residency.open("first", null)).toBe(true);
  residency.show(() => Promise.resolve(SCENE));
  await flush();

  return { container, residency };
}

describe("LevelResidencyService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
  });

  it("reveals what is shown once its scene is resident whole, and asks then what a level's sectors measure", async () => {
    const { container, residency } = await mockShowing();

    emitLoad({ isReady: false, scene: SCENE, sectorsTotal: 2 });
    await flush();

    expect(residency.isRevealed).toBe(false);
    expect(container.get(LevelViewportService).load?.scene).toBe(SCENE);

    emitLoad({ isReady: true, scene: SCENE, sectors: 2, sectorsTotal: 2 });
    await waitFor(() => expect(residency.resident.state.isReady).toBe(true));

    expect(residency.isRevealed).toBe(true);
    expect(listMockInvokeCalls(ERenderCommand.MEASURE_SURFACES)).toHaveLength(1);

    container.get(NativeViewportService).dispose();
  });

  it("measures nothing of a scene without sectors, as an editor scene is", async () => {
    const { container, residency } = await mockShowing();

    emitLoad({ isReady: true, scene: SCENE });
    await waitFor(() => expect(residency.resident.state.isReady).toBe(true));

    expect(listMockInvokeCalls(ERenderCommand.MEASURE_SURFACES)).toHaveLength(0);

    container.get(NativeViewportService).dispose();
  });

  it("lets go of what was said of the scene shown as another opens, telling whoever listens", async () => {
    const { container, residency } = await mockShowing();
    const onLeave = jest.fn<() => void>();

    residency.onLeave(onLeave);
    emitLoad({ isReady: true, scene: SCENE });
    await waitFor(() => expect(residency.resident.state.isReady).toBe(true));

    expect(residency.open("first", null)).toBe(false);
    expect(onLeave).not.toHaveBeenCalled();

    expect(residency.open("second", null)).toBe(true);

    expect(onLeave).toHaveBeenCalledTimes(1);
    expect(residency.sessionId).toBe("second");
    expect(residency.isRevealed).toBe(false);
    expect(residency.resident.state.isIdle).toBe(true);
    expect(container.get(LevelViewportService).load).toBeNull();

    container.get(NativeViewportService).dispose();
  });
});
