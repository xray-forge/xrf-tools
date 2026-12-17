import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, fireEvent, RenderResult } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { resetMockInvoke } from "@xrf/ipc/testing";
import { INVENTORY_ICON_GRID_SQUARE_BASE } from "@xrf/ipc/types/xrf-sprite";

import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";
import { mockLoadedVisual } from "@/core/visuals/fixtures/visual.mocks";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import {
  DEFAULT_VISUAL_ICON_SETTINGS,
  VISUAL_ICON_PRESETS,
} from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";

import { VisualIconPanel } from "./VisualIconPanel";

function renderPanel(isOpen: boolean = true): { render: RenderResult; service: VisualIconService } {
  const container: Container = mockVisualIconContainer();

  if (isOpen) {
    mockLoadedVisual(container.get(VisualLoadService));
  }

  return { render: renderWithProviders(<VisualIconPanel />, { container }), service: container.get(VisualIconService) };
}

describe("VisualIconPanel", () => {
  beforeEach(() => {
    localStorage.clear();
    resetMockInvoke();
  });

  it("asks for a visual with none open", () => {
    const { render } = renderPanel(false);

    expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("No visual open");
  });

  it("offers the icon's controls only while the viewport shows it", () => {
    const { render, service } = renderPanel();

    expect(render.queryByText("Key light")).toBeNull();

    fireEvent.click(render.getByLabelText("Icon view"));

    expect(service.isShown).toBe(true);
    expect(render.getByText("Key light")).toBeInTheDocument();
    expect(render.getByText("500 × 200 pixels")).toBeInTheDocument();
  });

  it("marks the preset a look is, none once it is changed, and resets to the default", () => {
    const { render, service } = renderPanel();

    act(() => service.setShown(true));

    fireEvent.click(render.getByRole("button", { name: "Dark metal" }));
    expect(service.settings.look).toEqual(VISUAL_ICON_PRESETS[1].look);
    expect(render.getByRole("button", { name: "Dark metal" })).toHaveAttribute("aria-pressed", "true");

    act(() => service.setSettings({ ...service.settings, look: { ...service.settings.look, contrast: 1 } }));
    expect(render.getByRole("button", { name: "Dark metal" })).toHaveAttribute("aria-pressed", "false");

    fireEvent.click(render.getByRole("button", { name: "Reset icon" }));
    expect(render.getByRole("button", { name: "Standard" })).toHaveAttribute("aria-pressed", "true");
    expect(render.getByRole("button", { name: "Reset icon" })).toBeDisabled();
  });

  it("sets each value back on its own, offering it only where the value has left the default", () => {
    const { render, service } = renderPanel();
    const { density, look, yaw } = DEFAULT_VISUAL_ICON_SETTINGS;

    act(() => service.setShown(true));
    expect(render.queryByRole("button", { name: /^Reset to/ })).toBeNull();

    act(() =>
      service.setSettings({
        ...service.settings,
        density: 4 * INVENTORY_ICON_GRID_SQUARE_BASE,
        look: { ...look, rim: { ...look.rim, color: [0, 0, 1], intensity: 5 } },
        yaw: 10,
      })
    );

    fireEvent.click(render.getByRole("button", { name: `Reset to default: ${yaw}°` }));
    expect(service.settings.yaw).toBe(yaw);

    fireEvent.click(render.getByRole("button", { name: `Reset to default: ${density}` }));
    expect(service.settings.density).toBe(density);

    fireEvent.click(render.getByRole("button", { name: "Reset to the default colour" }));
    expect(service.settings.look.rim).toEqual({ ...look.rim, intensity: 5 });

    fireEvent.click(render.getByRole("button", { name: `Reset to default: ${look.rim.intensity}` }));
    expect(service.settings).toEqual(DEFAULT_VISUAL_ICON_SETTINGS);
  });

  it("shows the model and its picture on the background chosen, which is no part of the icon", () => {
    const { render, service } = renderPanel();

    act(() => service.setShown(true));
    fireEvent.click(render.getByRole("button", { name: "Light" }));

    expect(service.backdrop).toBe(EPictureBackdrop.LIGHT);
    expect(render.getByTestId("visual-icon-picture").firstElementChild).toHaveStyle({
      backgroundColor: PICTURE_BACKDROP_COLORS[EPictureBackdrop.LIGHT],
    });
    expect(service.settings).toEqual(DEFAULT_VISUAL_ICON_SETTINGS);

    fireEvent.click(render.getByRole("button", { name: "Grid" }));
    expect(render.getByTestId("visual-icon-picture").firstElementChild).toHaveClass("checkerboard");
  });
});
