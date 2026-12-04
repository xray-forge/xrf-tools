import { expect } from "@jest/globals";
import { act, RenderResult, waitFor } from "@testing-library/react";
import { Binding, Container } from "@wirestate/core";
import { runInAction } from "@wirestate/mobx";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { LevelWeatherDescription, SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { RenderAppliedReport, RenderFrameReport } from "@xrf/ipc/types/xrf-renderer";
import { ReactNode } from "react";

import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { mockLevelWeatherDescription } from "@/core/level/fixtures/weather.mocks";
import { LevelSceneReadiness } from "@/core/level/lib/render/level-scene-readiness";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelRenderService } from "@/core/level/services/level-render";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { mockRenderAppliedReport, mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { EMPTY_RENDER_FRAME_REPORT } from "@/core/render/lib/native/contract/native-frame-report";
import { RenderDeviceService } from "@/core/render/services/render-device.service";
import { RenderSettingsService } from "@/core/render/services/render-settings.service";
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
  render: LevelRenderService;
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
  const container: Container = mockContainer([
    LevelLoadService,
    LevelConsoleProfileService,
    LevelViewService,
    LevelViewportService,
    LevelWeatherService,
    LevelRenderService,
    ...bindings,
  ]);

  return {
    container,
    load: container.get(LevelLoadService),
    consoleProfileService: container.get(LevelConsoleProfileService),
    render: container.get(LevelRenderService),
    renderSettings: container.get(RenderSettingsService),
    device: container.get(RenderDeviceService),
    view: container.get(LevelViewService),
    viewport: container.get(LevelViewportService),
    weather: container.get(LevelWeatherService),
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
 * @param render - The service hearing the viewport.
 * @param report - What the frame says, such as its size and how it was smoothed.
 */
export function noteLevelFrame(render: LevelRenderService, report: Partial<RenderFrameReport>): void {
  act(() => {
    runInAction(() => {
      render.frame = { ...EMPTY_RENDER_FRAME_REPORT, ...report };
    });
  });
}

/**
 * Stands in for a level the viewport drew whole, with none attached to ask what it holds.
 *
 * @param render - The service hearing the viewport.
 */
export function noteLevelRevealed(render: LevelRenderService): void {
  const shown: LevelSceneReadiness = render["shown"];
  const scene: number = 1;

  act(() => {
    shown.open("revealed", null);
    shown.noteShown(scene);
    shown.noteLoad(mockRenderLoadReport({ isReady: true, scene }));
  });
}

/**
 * Stands in for what the viewport last applied, the rest of it as nothing drawn.
 *
 * @param render - The service hearing the viewport.
 * @param report - What it applied, such as the sun or moon the sky draws.
 */
export function noteLevelApplied(render: LevelRenderService, report: Partial<RenderAppliedReport>): void {
  act(() => {
    runInAction(() => {
      render.applied = mockRenderAppliedReport(report);
    });
  });
}
