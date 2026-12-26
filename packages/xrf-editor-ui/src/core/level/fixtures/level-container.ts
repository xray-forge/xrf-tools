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
  /** Host of the level's native viewport. */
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
 * Creates a container with the services that a level view's toolbar and panels read.
 *
 * @param bindings - Extra services of the tool, such as the level viewer's own.
 * @returns The container and its services, for a test to set up and inspect.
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

/**
 * Render result of a level view with its services; `container` is the services' container.
 */
export type TLevelViewRenderResult = ILevelViewContainerDescriptor & Omit<RenderResult, "container">;

/**
 * Renders a part of the level view with the given services.
 *
 * @param ui - Element to render.
 * @param descriptor - Services it reads, already set up.
 * @returns The render result with the services.
 */
export function renderLevelView(ui: ReactNode, descriptor: ILevelViewContainerDescriptor): TLevelViewRenderResult {
  return { ...renderWithProviders(ui, { container: descriptor.container }), ...descriptor };
}

/**
 * Overrides of the level a test opens and of its weather.
 */
export interface ILevelViewOpening {
  level?: Partial<SelectedLevelDescription>;
  weather?: Partial<LevelWeatherDescription>;
}

/**
 * Renders a part of the level view over an open level, and waits until its weather is read.
 *
 * @param ui - Element to render.
 * @param descriptor - Services it reads, already set up.
 * @param opening - Overrides of the level and weather the backend answers with.
 * @returns The render result with the services.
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
 * Sets the frame report of the viewport.
 *
 * @param host - Host of the viewport.
 * @param report - Report fields to set; the rest are empty.
 */
export function noteLevelFrame(host: NativeViewportService, report: Partial<RenderFrameReport>): void {
  act(() => {
    runInAction(() => {
      host.frame = { ...EMPTY_RENDER_FRAME_REPORT, ...report };
    });
  });
}

/**
 * Marks the level as fully drawn without a viewport attached.
 *
 * @param residency - Service that follows the shown scene.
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
 * Sets the load report of the viewport.
 *
 * @param host - Host of the viewport.
 * @param report - Load report, or null for none yet.
 */
export function noteLevelLoad(host: NativeViewportService, report: Nullable<RenderLoadReport>): void {
  act(() => {
    runInAction(() => {
      host.load = report;
    });
  });
}

/**
 * Sets the camera of the viewport.
 *
 * @param host - Host of the viewport.
 * @param camera - Camera position and facing, in the level's own coordinates.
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
 * Sets the applied report of the viewport.
 *
 * @param host - Host of the viewport.
 * @param report - Report fields to set; the rest describe nothing drawn.
 */
export function noteLevelApplied(host: NativeViewportService, report: Partial<RenderAppliedReport>): void {
  act(() => {
    runInAction(() => {
      host.applied = mockRenderAppliedReport(report);
    });
  });
}
