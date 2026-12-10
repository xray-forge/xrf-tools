import { expect } from "@jest/globals";
import { act, RenderResult, waitFor } from "@testing-library/react";
import { Binding, Container } from "@wirestate/core";
import { runInAction } from "@wirestate/mobx";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { LevelWeatherDescription, SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { RenderAppliedReport, RenderFrameReport, RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { IPoint3, toRendererFacing, toRendererSpace } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { ReactNode } from "react";

import { mockLevelRenderBindings } from "@/core/level/fixtures/level-render";
import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { mockLevelWeatherDescription } from "@/core/level/fixtures/weather.mocks";
import { ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { LevelSceneReadiness } from "@/core/level/lib/render/level-scene-readiness";
import { LevelCameraService } from "@/core/level/services/level-camera";
import { LevelCapturesService } from "@/core/level/services/level-captures";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelPicksService } from "@/core/level/services/level-picks";
import { LevelRenderService } from "@/core/level/services/level-render";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { LevelWeatherPlaybackService } from "@/core/level/services/level-weather-playback";
import { mockRenderAppliedReport, mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { EMPTY_RENDER_FRAME_REPORT } from "@/core/render/lib/native/contract/native-frame-report";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { RenderSettingsService } from "@/core/render/services/render-settings";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";

export interface ILevelViewContainerDescriptor {
  container: Container;
  load: LevelLoadService;
  consoleProfileService: LevelConsoleProfileService;
  view: LevelViewService;
  viewport: LevelViewportService;
  weather: LevelWeatherService;
  /** What hosts the level's native viewport: its frames, what it applied, and why it cannot draw. */
  host: NativeViewportService;
  residency: LevelResidencyService;
  render: LevelRenderService;
  camera: LevelCameraService;
  drawing: LevelDrawingService;
  picks: LevelPicksService;
  weatherPlayback: LevelWeatherPlaybackService;
  captures: LevelCapturesService;
  renderSettings: RenderSettingsService;
  device: RenderDeviceService;
}

/**
 * Builds the services a level view's toolbar and panels read, as the level viewer binds them.
 *
 * @param bindings - Services of the tool over the view's, such as the level viewer's own.
 * @returns The container, and the services a test sets state on and reads back.
 */
export function mockLevelViewContainer(bindings: Array<Binding> = []): ILevelViewContainerDescriptor {
  const container: Container = mockContainer([...mockLevelRenderBindings(), ...bindings]);

  return {
    camera: container.get(LevelCameraService),
    captures: container.get(LevelCapturesService),
    consoleProfileService: container.get(LevelConsoleProfileService),
    container,
    device: container.get(RenderDeviceService),
    drawing: container.get(LevelDrawingService),
    host: container.get(NativeViewportService),
    load: container.get(LevelLoadService),
    picks: container.get(LevelPicksService),
    render: container.get(LevelRenderService),
    renderSettings: container.get(RenderSettingsService),
    residency: container.get(LevelResidencyService),
    view: container.get(LevelViewService),
    viewport: container.get(LevelViewportService),
    weather: container.get(LevelWeatherService),
    weatherPlayback: container.get(LevelWeatherPlaybackService),
  };
}

/** What a level view rendered beside the services behind it, `container` naming the services' container. */
export type TLevelViewRenderResult = ILevelViewContainerDescriptor & Omit<RenderResult, "container">;

/**
 * Renders a part of the level view with the services given.
 *
 * @param ui - What to render.
 * @param descriptor - The services it reads, set up as the case needs.
 * @returns The render result and the services, to query the one and read the other back.
 */
export function renderLevelView(ui: ReactNode, descriptor: ILevelViewContainerDescriptor): TLevelViewRenderResult {
  return { ...renderWithProviders(ui, { container: descriptor.container }), ...descriptor };
}

/** The level a view opens, and the weather its game names. */
export interface ILevelViewOpening {
  level?: Partial<SelectedLevelDescription>;
  weather?: Partial<LevelWeatherDescription>;
}

/**
 * Renders a part of the level view over an open level, once its weather is read.
 *
 * @param ui - What to render.
 * @param descriptor - The services it reads, set up as the case needs.
 * @param opening - The level and the weather the backend answers with.
 * @returns The render result and the services.
 */
export async function renderOpenLevelView(
  ui: ReactNode,
  descriptor: ILevelViewContainerDescriptor,
  opening: ILevelViewOpening = {}
): Promise<TLevelViewRenderResult> {
  mockIpcCommands({
    [ELevelsCommand.RESTORE_LEVEL]: mockSessionResponse(mockSelectedLevelDescription(opening.level)),
    [ELevelsCommand.DESCRIBE_WEATHER]: mockSessionResponse(mockLevelWeatherDescription(opening.weather)),
  });

  const rendered: TLevelViewRenderResult = renderLevelView(ui, descriptor);

  await waitFor(() => expect(descriptor.weather.description.isReady).toBe(true));
  await waitFor(() => expect(descriptor.weather.cycle.isLoading).toBe(false));

  return rendered;
}

/**
 * Stands in for a frame the viewport reported, the rest of it empty.
 *
 * @param host - What hosts the viewport.
 * @param report - What the frame says, such as its size and how it was smoothed.
 */
export function noteLevelFrame(host: NativeViewportService, report: Partial<RenderFrameReport>): void {
  act(() => {
    runInAction(() => {
      host.frame = { ...EMPTY_RENDER_FRAME_REPORT, ...report };
    });
  });
}

/**
 * Stands in for a level the viewport drew whole, with none attached to ask what it holds.
 *
 * @param residency - What follows the scene the level is shown in.
 */
export function noteLevelRevealed(residency: LevelResidencyService): void {
  const shown: LevelSceneReadiness = residency["readiness"];
  const scene: number = 1;

  act(() => {
    shown.open("revealed", null);
    shown.noteShown(scene);
    shown.noteLoad(mockRenderLoadReport({ isReady: true, scene }));
  });
}

/**
 * Stands in for how far the viewport's scene has loaded.
 *
 * @param host - What hosts the viewport.
 * @param report - The load report, or null for none yet.
 */
export function noteLevelLoad(host: NativeViewportService, report: Nullable<RenderLoadReport>): void {
  act(() => {
    runInAction(() => {
      host.load = report;
    });
  });
}

/**
 * Stands in for where the viewport's camera stands, as the readouts state it.
 *
 * @param host - What hosts the viewport.
 * @param camera - Where the camera is and where it faces, in the level's own coordinates.
 */
export function noteLevelCamera(host: NativeViewportService, camera: ILevelCamera): void {
  const position: IPoint3 = toRendererSpace(camera.position);
  const facing: IPoint3 = toRendererFacing(camera);

  act(() => {
    runInAction(() => {
      host.camera = {
        position: [position.x, position.y, position.z],
        target: [position.x + facing.x, position.y + facing.y, position.z + facing.z],
      };
    });
  });
}

/**
 * Stands in for what the viewport last applied, the rest of it as nothing drawn.
 *
 * @param host - What hosts the viewport.
 * @param report - What it applied, such as the sun or moon the sky draws.
 */
export function noteLevelApplied(host: NativeViewportService, report: Partial<RenderAppliedReport>): void {
  act(() => {
    runInAction(() => {
      host.applied = mockRenderAppliedReport(report);
    });
  });
}
