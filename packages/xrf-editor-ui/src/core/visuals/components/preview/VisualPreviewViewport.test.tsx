import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, RenderResult } from "@testing-library/react";
import { Binding, Container } from "@wirestate/core";
import { makeAutoObservable } from "@wirestate/mobx";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { listMockInvokeCalls, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { ERenderViewportEvent } from "@xrf/ipc/types/xrf-renderer-contract";

import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { mockVisualModelViews } from "@/core/visuals/fixtures/visual.mocks";
import { BIND_POSE, IVisualRenderSource, VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { VisualRenderService } from "@/core/visuals/services/visual-render";
import { VisualViewService } from "@/core/visuals/services/visual-view";
import { flush } from "@/fixtures/utils/promise";
import { renderWithProviders } from "@/fixtures/utils/render";

import { VisualPreviewViewport } from "./VisualPreviewViewport";

let bindings: Array<Binding>;

beforeEach(() => {
  resetMockInvoke();
  resetMockChannels();
  mockIpcCommands({ [ERenderCommand.ATTACH_VIEWPORT]: 1 });

  const source: IVisualRenderSource = makeAutoObservable<IVisualRenderSource>(
    { hasBump: false, model: mockVisualModelViews(), pose: BIND_POSE, sessionId: "open" },
    {},
    { deep: false }
  );

  bindings = [
    VisualLoadService,
    VisualViewService,
    NativeViewportService,
    VisualRenderService,
    { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (container: Container) => [container.get(VisualRenderService)] },
    { factory: () => source, token: VISUAL_RENDER_SOURCE },
  ];
});

describe("VisualPreviewViewport", () => {
  it("attaches one native viewport, shows the open model in it, and lets it go when unmounted", async () => {
    const { unmount } = renderWithProviders(<VisualPreviewViewport />, { bindings });

    await act(flush);

    expect(listMockInvokeCalls(ERenderCommand.ATTACH_VIEWPORT)).toHaveLength(1);
    expect(listMockInvokeCalls(EVisualsCommand.SHOW_MODEL).map(({ sessionId }) => sessionId)).toEqual(["open"]);

    unmount();
    await flush();

    expect(listMockInvokeCalls(ERenderCommand.DETACH_VIEWPORT)).toHaveLength(1);
  });

  it("covers the viewport and says why when the renderer fails", async () => {
    const view: RenderResult = renderWithProviders(<VisualPreviewViewport />, { bindings });

    await act(flush);
    act(() =>
      getMockViewportEvents().onmessage({
        kind: ERenderViewportEvent.FAILURE,
        message: "No GPU adapter",
      })
    );

    expect(view.getByTestId("render-failure-cover")).toHaveTextContent("No GPU adapter");
    expect(view.queryByTestId("render-frame-readout")).not.toBeInTheDocument();

    view.unmount();
  });
});
