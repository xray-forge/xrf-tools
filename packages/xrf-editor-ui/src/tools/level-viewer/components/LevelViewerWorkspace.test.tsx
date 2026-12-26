import { describe, expect, it, jest } from "@jest/globals";
import { act, fireEvent, RenderResult, within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { Container } from "@wirestate/core";
import { runInAction } from "@wirestate/mobx";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { IPoint3 } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { noteLevelCamera, noteLevelLoad, noteLevelRevealed } from "@/core/level/fixtures/level-container";
import { ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { EMPTY_RENDER_FRAME_REPORT } from "@/core/render/lib/native/contract/native-frame-report";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { ApplicationStatusBar } from "@/core/shell/status-bar/ApplicationStatusBar";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { LevelViewerWorkspace } from "@/tools/level-viewer/components/LevelViewerWorkspace";
import { container as LEVEL_VIEWER_CONTAINER } from "@/tools/level-viewer/runtime";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";

function camera(position: Partial<IPoint3> = {}): ILevelCamera {
  return {
    // A quarter turn, shown as 90 degrees.
    heading: Math.PI / 2,
    pitch: 0,
    position: { x: -243.75, y: 12.5, z: 87.25, ...position },
  };
}

function mockLevelViewerContainer(): Container {
  return mockContainer([...(LEVEL_VIEWER_CONTAINER.bindings ?? [])]);
}

function renderReporting(onRender: () => void = () => undefined): {
  loader: LevelLoadService;
  host: NativeViewportService;
  view: RenderResult;
} {
  const container: Container = mockLevelViewerContainer();

  const view: RenderResult = renderWithProviders(
    <>
      <LevelViewerWorkspace
        name={"levels\\zaton"}
        renderViewport={() => {
          onRender();

          return <div data-testid={"stub-viewport"} />;
        }}
      />
      <ApplicationStatusBar />
    </>,
    { container, route: "/level-viewer" }
  );

  return {
    host: container.get(NativeViewportService),
    loader: container.get(LevelLoadService),
    view,
  };
}

function renderLayout(
  overrides: Partial<Parameters<typeof LevelViewerWorkspace>[0]> = {},
  load: Nullable<RenderLoadReport> = null
): RenderResult {
  const container: Container = mockLevelViewerContainer();

  noteLevelLoad(container.get(NativeViewportService), load);

  return renderWithProviders(
    <LevelViewerWorkspace
      name={"levels\\zaton"}
      renderViewport={() => <div data-testid={"stub-viewport"} />}
      {...overrides}
    />,
    { container, route: "/level-viewer" }
  );
}

function toLoad(sectors: number, textures: number = 0): RenderLoadReport {
  const read: Nullable<number> = sectors < 24 ? null : 1;

  return mockRenderLoadReport({
    durations: { grass: read, lights: read, particles: read, ready: null, sectors: read, spawn: read },
    sectors,
    sectorsTotal: 24,
    textures,
    texturesTotal: 40,
    textureBytes: 0,
  });
}

async function openShow(view: RenderResult): Promise<HTMLElement> {
  await userEvent.click(view.getByRole("button", { name: "Show" }));

  return view.findByRole("dialog", { name: "Show" });
}

describe("LevelViewerWorkspace", () => {
  it("draws the level and names it", () => {
    const view: RenderResult = renderLayout();

    expect(view.getByTestId("stub-viewport")).toBeInTheDocument();
    expect(view.getByText("levels\\zaton")).toBeInTheDocument();
  });

  it("reports opening a level over the viewport", () => {
    const view: RenderResult = renderLayout({ isLoading: true, name: null });

    expect(view.getByRole("status")).toHaveTextContent("Opening level");
  });

  // A header added after the open would shrink the viewport and resize the render targets.
  it("heads the viewport with the level being opened, and holds nothing open for it", () => {
    const view: RenderResult = renderLayout({ isLoading: true, name: null, pending: "levels\\zaton" });

    expect(view.getByTestId("level-file-header")).toHaveTextContent("levels\\zaton");
    expect(view.getByRole("status")).toHaveTextContent("Opening level");
    expect(view.queryByTestId("level-viewport-pick")).not.toBeInTheDocument();
  });

  it("covers a level being read until it has been drawn whole", () => {
    const view: RenderResult = renderLayout({}, toLoad(3));

    expect(view.getByTestId("level-viewport-cover")).toHaveClass("opacity-100");
    expect(view.getByTestId("level-viewport-cover")).toHaveTextContent("Reading sectors, 3 of 24");
  });

  it("says it uploads the textures once every sector is read", () => {
    const view: RenderResult = renderLayout({}, toLoad(24, 10));

    expect(view.getByTestId("level-viewport-cover")).toHaveTextContent("Uploading textures, 10 of 40");
  });

  it("keeps the level covered and says why when the renderer fails", () => {
    const container: Container = mockLevelViewerContainer();

    noteLevelRevealed(container.get(LevelResidencyService));
    runInAction(() => {
      container.get(NativeViewportService)["drawFailure"] = "No GPU adapter";
    });

    const view: RenderResult = renderWithProviders(
      <LevelViewerWorkspace name={"levels\\zaton"} renderViewport={() => <div data-testid={"stub-viewport"} />} />,
      { container, route: "/level-viewer" }
    );

    expect(view.getByTestId("level-viewport-cover")).toHaveClass("opacity-100");
    expect(view.getByRole("alert")).toHaveTextContent("The renderer stoppedNo GPU adapter");
    expect(view.queryByRole("progressbar")).not.toBeInTheDocument();
  });

  it("lays the viewport out nowhere while a capture covers it", () => {
    const container: Container = mockLevelViewerContainer();
    const view: RenderResult = renderWithProviders(<LevelViewerWorkspace name={"levels\\zaton"} />, {
      container,
      route: "/level-viewer",
    });

    expect(view.getByTestId("level-viewport")).not.toHaveClass("hidden");

    act(() => {
      container.get(LevelViewerCaptureService)["isViewHeld"] = true;
    });
    expect(view.getByTestId("level-viewport")).toHaveClass("hidden");
    expect(view.getByTestId("level-viewer-capture-cover")).toBeInTheDocument();
  });

  it("says nothing is open when nothing is", () => {
    const view: RenderResult = renderLayout({ name: null });

    expect(view.getByText("No level open")).toBeInTheDocument();
  });

  it("reports why an open failed and offers it again", () => {
    const onRetry = jest.fn();
    const view: RenderResult = renderLayout({ error: "level carries no visuals chunk", name: null, onRetry });

    expect(view.getByText("level carries no visuals chunk")).toBeInTheDocument();

    fireEvent.click(view.getByRole("button", { name: "Retry" }));

    expect(onRetry).toHaveBeenCalledTimes(1);
  });

  it("returns to the picker through the tool breadcrumb", () => {
    const onBack = jest.fn();
    const view: RenderResult = renderLayout({ onBack });

    fireEvent.click(view.getByRole("button", { name: "Back to Level viewer" }));

    expect(onBack).toHaveBeenCalledTimes(1);
  });

  it("closes the open level from the file header", () => {
    const onDeselect = jest.fn();
    const view: RenderResult = renderLayout({ onDeselect });

    fireEvent.click(view.getByRole("button", { name: "Close level" }));

    expect(onDeselect).toHaveBeenCalledTimes(1);
  });

  it("says where the camera is and which way it faces", async () => {
    const { host, view } = renderReporting();

    noteLevelCamera(host, camera());

    expect(await view.findByText("x -243.8 y 12.5 z 87.3")).toBeInTheDocument();
    expect(view.getByText("h 90.0° p 0.0°")).toBeInTheDocument();
  });

  it("takes both readouts off the viewport together", async () => {
    const { host, view } = renderReporting();

    noteLevelCamera(host, camera());

    expect(view.getByTestId("level-viewport-metrics")).toBeInTheDocument();
    expect(view.getByTestId("level-viewport-coordinates")).toBeInTheDocument();

    await userEvent.click(within(await openShow(view)).getByRole("checkbox", { name: "Readouts" }));

    expect(view.queryByTestId("level-viewport-metrics")).not.toBeInTheDocument();
    expect(view.queryByTestId("level-viewport-coordinates")).not.toBeInTheDocument();
  });

  // The readout updates four times a second while a level is open.
  it("redraws nothing that draws the level when the viewport reports", async () => {
    let renders: number = 0;
    const { host, view } = renderReporting(() => {
      renders += 1;
    });

    await view.findByTestId("stub-viewport");

    const before: number = renders;

    for (let tick = 0; tick < 20; tick += 1) {
      noteLevelCamera(host, camera({ x: tick }));
    }

    expect(await view.findByText("x 19.0 y 12.5 z 87.3")).toBeInTheDocument();
    expect(renders).toBe(before);
  });

  it("lists each pass's GPU time in the readout while the renderer reports them timed", () => {
    const { host, view } = renderReporting();

    noteLevelCamera(host, camera());
    act(() => {
      runInAction(() => {
        host.frame = {
          ...EMPTY_RENDER_FRAME_REPORT,
          isGpuTimed: true,
          passes: [{ gpuTime: 0.5, name: "gbuffer" }],
        };
      });
    });

    expect(view.getByTestId("render-frame-passes")).toHaveTextContent("GPU0.50 msgbuffer0.50");

    act(() => {
      runInAction(() => {
        host.frame = EMPTY_RENDER_FRAME_REPORT;
      });
    });

    expect(view.queryByTestId("render-frame-passes")).not.toBeInTheDocument();
  });

  // Sectors arrive many times a second while a level is read.
  it("redraws nothing that draws the level as sectors arrive", async () => {
    let renders: number = 0;
    const { host, view } = renderReporting(() => {
      renders += 1;
    });

    await view.findByTestId("stub-viewport");

    const before: number = renders;

    for (let loaded = 0; loaded <= 20; loaded += 1) {
      noteLevelLoad(host, toLoad(loaded));
    }

    expect(await view.findByText("Reading sectors, 20 of 24…")).toBeInTheDocument();
    expect(renders).toBe(before);
  });
});
