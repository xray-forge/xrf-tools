import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { fireEvent, RenderResult } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { resetMockInvoke } from "@xrf/ipc/testing";

import { noteLevelLoad } from "@/core/level/fixtures/level-container";
import { mockRenderLoadReport } from "@/core/render/fixtures/render.mocks";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { LevelEditorWorkspace } from "@/tools/xray-level-editor/components/LevelEditorWorkspace";
import { container as LEVEL_EDITOR_CONTAINER } from "@/tools/xray-level-editor/runtime";

const SCENE: string = "C:\\rawdata\\levels\\labx8.level";

function renderLayout(
  overrides: Partial<Parameters<typeof LevelEditorWorkspace>[0]> = {},
  prepare: (container: Container) => void = () => undefined
): RenderResult {
  const container: Container = mockContainer([...(LEVEL_EDITOR_CONTAINER.bindings ?? [])]);

  prepare(container);

  return renderWithProviders(
    <LevelEditorWorkspace name={SCENE} renderViewport={() => <div data-testid={"stub-viewport"} />} {...overrides} />,
    { container, route: "/xray-level-editor" }
  );
}

describe("LevelEditorWorkspace", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("heads the workspace with the scene and covers its viewport until the scene is drawn", () => {
    const { getByTestId } = renderLayout();

    expect(getByTestId("level-editor-file-header")).toHaveTextContent(SCENE);
    expect(getByTestId("stub-viewport")).toBeInTheDocument();
    expect(getByTestId("level-viewport-cover")).toHaveClass("opacity-100");
    expect(getByTestId("level-viewport-cover")).toHaveTextContent("Preparing the scene…");
  });

  it("says what the scene's load waits for", () => {
    const { getByTestId } = renderLayout({}, (container: Container) =>
      noteLevelLoad(
        container.get(NativeViewportService),
        mockRenderLoadReport({
          durations: { grass: 1, lights: 1, particles: 1, ready: null, sectors: 1, spawn: 1 },
          isReady: false,
          textures: 3,
          texturesTotal: 40,
          textureBytes: 0,
        })
      )
    );

    expect(getByTestId("level-viewport-cover")).toHaveTextContent("Uploading textures, 3 of 40…");
  });

  it("counts the scene's objects as it compiles them", () => {
    const { getByTestId } = renderLayout({}, (container: Container) =>
      noteLevelLoad(
        container.get(NativeViewportService),
        mockRenderLoadReport({
          durations: { grass: null, lights: null, particles: null, ready: null, sectors: 1, spawn: null },
          isReady: false,
          models: 120,
          modelsTotal: 949,
          textures: 3,
          texturesTotal: 40,
          textureBytes: 0,
        })
      )
    );

    expect(getByTestId("level-viewport-cover")).toHaveTextContent("Compiling the scene's objects, 120 of 949…");
  });

  it("heads the workspace with the scene being opened, and says it is opening", () => {
    const { getByTestId } = renderLayout({ isLoading: true, name: null, pending: SCENE });

    expect(getByTestId("level-editor-file-header")).toHaveTextContent(SCENE);
    expect(getByTestId("level-viewport-cover")).toHaveTextContent("Opening scene…");
  });

  it("says a scene changed since it was read", () => {
    const { getByTestId } = renderLayout({ isStale: true });

    expect(getByTestId("level-editor-file-header")).toHaveTextContent("Changed since read");
  });

  it("reports why an open failed and offers it again", () => {
    const onRetry = jest.fn();
    const { getByRole, queryByTestId } = renderLayout({ error: "The .level holds no [version]", name: null, onRetry });

    expect(getByRole("alert")).toHaveTextContent("The .level holds no [version]");
    expect(queryByTestId("level-viewport-cover")).toBeNull();

    fireEvent.click(getByRole("button", { name: "Retry" }));

    expect(onRetry).toHaveBeenCalledTimes(1);
  });

  it("returns to the open form through the tool breadcrumb, and closes the scene from its header", () => {
    const onBack = jest.fn();
    const onClose = jest.fn();
    const { getByRole } = renderLayout({ onBack, onClose });

    fireEvent.click(getByRole("button", { name: "Back to X-Ray level editor" }));
    fireEvent.click(getByRole("button", { name: "Close scene" }));

    expect(onBack).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it("offers the camera's lens and speeds in the toolbar", () => {
    const { getByTestId } = renderLayout();

    expect(getByTestId("level-camera-action")).toBeInTheDocument();
  });

  it("publishes the Outliner on the left, which lists nothing while no scene is open", () => {
    const { getByText } = renderLayout({ name: null });

    expect(getByText("No scene open. Open one to list what it holds.")).toBeInTheDocument();
  });
});
