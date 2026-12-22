import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { Container } from "@wirestate/core";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { listMockInvokeCalls, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { ViewportEvent } from "@xrf/ipc/types/xrf-editor-render";
import { ERenderViewportEvent } from "@xrf/ipc/types/xrf-renderer-contract";
import { EWorldViewportEvent } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import {
  INativeViewportBehavior,
  INativeViewportHost,
  NATIVE_VIEWPORT_BEHAVIORS,
  NativeViewportService,
} from "@/core/render/services/native-viewport";
import { mockContainer } from "@/fixtures/utils/container";
import { deferred, flush, IDeferred } from "@/fixtures/utils/promise";

const VIEWPORT: number = 3;

function emit(event: unknown): void {
  getMockViewportEvents().onmessage(event as ViewportEvent);
}

function mockService(behaviors: ReadonlyArray<INativeViewportBehavior> = []): {
  container: Container;
  service: NativeViewportService;
} {
  mockIpcCommands({ [ERenderCommand.ATTACH_VIEWPORT]: VIEWPORT, [ERenderCommand.RETAIN]: 7 });

  const container: Container = mockContainer([
    NativeViewportService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, value: behaviors },
  ]);

  return { container, service: container.get(NativeViewportService) };
}

/** A page holding the element a viewport fills, whose background the viewport's hole clears once revealed. */
function mockPage(): { page: HTMLElement; element: HTMLElement } {
  const page: HTMLElement = document.createElement("div");
  const element: HTMLElement = document.createElement("div");

  page.style.background = "rgb(40, 50, 60)";
  page.append(element);
  document.body.append(page);

  return { element, page };
}

describe("NativeViewportService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
  });

  it("retains the renderer while its tool is open, attaching nothing until a view asks", async () => {
    const { container } = mockService();

    container.provision();
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.RETAIN)).toHaveLength(1);
    expect(listMockInvokeCalls(ERenderCommand.ATTACH_VIEWPORT)).toHaveLength(0);

    container.deprovision();
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.RELEASE_RETAIN)).toEqual([{ retain: 7 }]);
  });

  it("attaches the tool's behaviors in their order, and stops them in that order as the view goes", async () => {
    const said: Array<string> = [];

    function mockBehavior(name: string): INativeViewportBehavior {
      return {
        attach: (viewport: NativeViewport, host: INativeViewportHost) => {
          said.push(`${name} attached to ${viewport instanceof NativeViewport && host.container ? "it" : "nothing"}`);

          return [() => said.push(`${name} stopped`)];
        },
      };
    }

    const { service } = mockService([mockBehavior("show"), mockBehavior("camera")]);

    service.attach(document.createElement("div"));
    service.detach();
    await flush();

    expect(said).toEqual(["show attached to it", "camera attached to it", "show stopped", "camera stopped"]);
    expect(listMockInvokeCalls(ERenderCommand.DETACH_VIEWPORT)).toEqual([{ viewport: VIEWPORT }]);
  });

  it("holds what the viewport reports, and forgets it once the view goes", async () => {
    const { service } = mockService();

    service.attach(document.createElement("div"));
    await flush();

    emit({ kind: ERenderViewportEvent.FRAME, report: { framesPerSecond: 144, passes: [] } });
    emit({ kind: ERenderViewportEvent.APPLIED, report: { sun: "sun_noon" } });
    emit({ kind: ERenderViewportEvent.LOAD, report: mockRenderLoadReport({ isReady: true, scene: 2 }) });
    emit({ kind: EWorldViewportEvent.CAMERA, pose: { position: [1, 2, 3] } });
    emit({ kind: EWorldViewportEvent.WEATHER, report: { section: "default" } });

    expect(service.frame.framesPerSecond).toBe(144);
    expect(service.applied).toEqual({ sun: "sun_noon" });
    expect(service.load).toMatchObject({ isReady: true, scene: 2 });
    expect(service.camera).toEqual({ position: [1, 2, 3] });
    expect(service.weather).toEqual({ section: "default" });

    service.detach();

    expect(service.frame.framesPerSecond).toBe(0);
    expect([service.applied, service.load, service.camera, service.weather]).toEqual([null, null, null, null]);
  });

  it("reveals the viewport by its first frame, or once a behavior that defers it says", async () => {
    const shown = mockPage();
    const { service } = mockService();

    service.attach(shown.element);
    await flush();
    emit({ kind: ERenderViewportEvent.FRAME, report: { framesPerSecond: 60 } });

    expect(shown.page.style.background).toBe("transparent");

    service.dispose();
    shown.page.remove();
    resetMockChannels();

    const deferring = mockPage();
    const late: NativeViewportService = mockService([{ attach: () => [], isRevealDeferred: true }]).service;

    late.attach(deferring.element);
    await flush();
    emit({ kind: ERenderViewportEvent.FRAME, report: { framesPerSecond: 60 } });

    expect(deferring.page.style.background).toBe("rgb(40, 50, 60)");

    late.reveal();

    expect(deferring.page.style.background).toBe("transparent");

    late.dispose();
    deferring.page.remove();
  });

  it("hands on the scene a show draws, holds why one failed, and drops one replaced since", async () => {
    const { service } = mockService();
    const first: IDeferred<Nullable<number>> = deferred<Nullable<number>>();
    const onShown = jest.fn<(scene: Nullable<number>) => void>();

    service.attach(document.createElement("div"));
    service.show(() => first.promise, onShown);
    service.show(() => Promise.resolve(4), onShown);
    first.resolve(3);
    await flush();

    expect(onShown.mock.calls).toEqual([[4]]);

    service.show(() => Promise.reject(new Error("No such model")), onShown);
    await flush();

    expect(service.failure).toBe("No such model");

    service.show(() => Promise.resolve(5), onShown);

    expect(service.failure).toBeNull();

    service.dispose();
  });

  // What was shown before would otherwise state its progress over what is shown next.
  it("forgets how far the last scene loaded as another show is asked", async () => {
    const { service } = mockService();

    service.attach(document.createElement("div"));
    emit({ kind: ERenderViewportEvent.LOAD, report: mockRenderLoadReport({ isReady: false, scene: 2 }) });

    expect(service.load?.scene).toBe(2);

    service.show(
      () => Promise.resolve(3),
      () => undefined
    );

    expect(service.load).toBeNull();

    service.dispose();
  });

  it("says why the viewport cannot be drawn until the renderer recovers", async () => {
    const { service } = mockService();

    service.attach(document.createElement("div"));
    await flush();
    emit({ kind: ERenderViewportEvent.FAILURE, message: "No GPU adapter" });
    expect(service.failure).toBe("No GPU adapter");

    emit({ kind: ERenderViewportEvent.RECOVERY });
    expect(service.failure).toBeNull();

    service.dispose();
  });

  it("says why the viewport cannot be drawn until a view attaches it again", async () => {
    const { service } = mockService();

    service.attach(document.createElement("div"));
    await flush();
    emit({ kind: ERenderViewportEvent.FAILURE, message: "No GPU adapter" });

    expect(service.failure).toBe("No GPU adapter");

    service.attach(document.createElement("div"));

    expect(service.failure).toBeNull();

    service.dispose();
  });

  it("tells the fly camera's speed steps to whoever listens, until they stop", async () => {
    const { service } = mockService();
    const onFlySpeed = jest.fn<(steps: number) => void>();
    const stop: () => void = service.onFlySpeed(onFlySpeed);

    service.attach(document.createElement("div"));
    await flush();
    emit({ kind: EWorldViewportEvent.FLY_SPEED, steps: 2 });
    stop();
    emit({ kind: EWorldViewportEvent.FLY_SPEED, steps: -1 });

    expect(onFlySpeed.mock.calls).toEqual([[2]]);

    service.dispose();
  });

  it("follows whether the viewport holds the page's focus, which it no longer does once let go", () => {
    const { service } = mockService();
    const element: HTMLElement = document.createElement("div");

    service.attach(element);
    element.dispatchEvent(new FocusEvent("focus"));

    expect(service.isFocused).toBe(true);

    element.dispatchEvent(new FocusEvent("blur"));

    expect(service.isFocused).toBe(false);

    element.dispatchEvent(new FocusEvent("focus"));
    service.detach();

    expect(service.isFocused).toBe(false);
  });
});
