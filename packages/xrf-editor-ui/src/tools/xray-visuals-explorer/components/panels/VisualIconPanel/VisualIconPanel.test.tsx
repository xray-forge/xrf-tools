import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, fireEvent, RenderResult } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { AssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { ICON_PRESETS } from "@xrf/ipc/types/xrf-icon-renderer";
import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { EWeaponAddonKind, EWeaponAddonStatus } from "@xrf/ipc/types/xrf-weapon";

import { mockItem } from "@/core/icons/fixtures/item.mocks";
import { toUnfinishedIcon } from "@/core/icons/lib/icon-settings";
import { EPictureBackdrop, PICTURE_BACKDROP_COLORS } from "@/core/render/lib/surface/picture-backdrop";
import {
  mockLoadedVisual,
  mockSelectedVisual,
  mockVisualBone,
  mockVisualDescription,
} from "@/core/visuals/fixtures/visual.mocks";
import { VisualLoadService } from "@/core/visuals/services/visual-load";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockWeaponAddonSlot } from "@/tools/xray-visuals-explorer/fixtures/visual-addons.mocks";
import { mockVisualIconContainer } from "@/tools/xray-visuals-explorer/fixtures/visual-icon.mocks";
import { DEFAULT_VISUAL_ICON_SETTINGS } from "@/tools/xray-visuals-explorer/lib/icon/visual-icon-settings";
import { VisualIconService } from "@/tools/xray-visuals-explorer/services/visual-icon";
import { VisualItemsService } from "@/tools/xray-visuals-explorer/services/visual-items";
import { VisualsService } from "@/tools/xray-visuals-explorer/services/visuals";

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
    expect(render.getByText("1000 × 400 pixels")).toBeInTheDocument();
  });

  it("shows the item's icon beside the model's where the model was opened as an item", async () => {
    const container: Container = mockVisualIconContainer();

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({ source })
      ),
    });

    const render: RenderResult = renderWithProviders(<VisualIconPanel />, { container });

    await act(async () =>
      container.get(VisualItemsService).open({
        ...mockItem("wpn_pm"),
        isModelFound: true,
        visual: "meshes\\wpn\\wpn_pm.ogf",
      })
    );

    expect(render.getByTestId("visual-icon-original")).toBeInTheDocument();
    expect(render.getByRole("img", { name: "wpn_pm" })).toBeInTheDocument();
  });

  it("opens a weapon without the addons it takes, and fits each by its switch", async () => {
    const container: Container = mockVisualIconContainer();

    mockIpcCommands({
      [EVisualsCommand.OPEN_MODEL]: mockSessionResponse(({ source }: { source: AssetSource }) =>
        mockSelectedVisual({
          description: mockVisualDescription({
            bones: ["wpn_scope", "wpn_silencer"].map((name: string) => mockVisualBone({ name })),
          }),
          source,
        })
      ),
    });

    const render: RenderResult = renderWithProviders(<VisualIconPanel />, { container });

    await act(async () =>
      container.get(VisualItemsService).open({
        ...mockItem("wpn_ak74", {
          addons: {
            slots: [
              mockWeaponAddonSlot(EWeaponAddonKind.SCOPE, {
                addons: [{ section: "wpn_addon_scope", offset: { x: 0.94, y: 0 } }],
              }),
              mockWeaponAddonSlot(EWeaponAddonKind.SILENCER, { status: EWeaponAddonStatus.DISABLED }),
            ],
          },
        }),
        isModelFound: true,
        visual: "meshes\\wpn\\wpn_ak74.ogf",
      })
    );

    const { hiddenBoneIndices: bare } = container.get(VisualsService);

    expect(bare).toEqual(new Set([0, 1]));
    expect(render.getByText("Fits wpn_addon_scope")).toBeInTheDocument();
    expect(render.queryByLabelText("Silencer")).toBeNull();

    fireEvent.click(render.getByLabelText("Scope"));
    expect(container.get(VisualsService).hiddenBoneIndices).toEqual(new Set([1]));
  });

  it("marks the preset a look is, none once it is changed, and resets to the default", () => {
    const { render, service } = renderPanel();

    act(() => service.setShown(true));

    fireEvent.click(render.getByRole("button", { name: "Dark metal" }));
    expect(service.settings.look).toEqual(ICON_PRESETS[2].look);
    expect(render.getByRole("button", { name: "Dark metal" })).toHaveAttribute("aria-pressed", "true");

    act(() => service.setSettings({ ...service.settings, look: { ...service.settings.look, contrast: 1 } }));
    expect(render.getByRole("button", { name: "Dark metal" })).toHaveAttribute("aria-pressed", "false");

    fireEvent.click(render.getByRole("button", { name: "Reset icon" }));
    expect(render.getByRole("button", { name: "Neutral" })).toHaveAttribute("aria-pressed", "true");
    expect(render.getByRole("button", { name: "Reset icon" })).toBeDisabled();
  });

  it("compares the icon only while held, and only where it has an effect to be shown without", () => {
    const { render, service } = renderPanel();

    act(() => service.setShown(true));

    const button: HTMLElement = render.getByRole("button", { name: "Hold to compare" });

    act(() => service.setSettings(toUnfinishedIcon(service.settings)));
    expect(button).toBeDisabled();

    act(() => service.setSettings(DEFAULT_VISUAL_ICON_SETTINGS));
    expect(button).toBeEnabled();

    fireEvent.keyDown(button, { key: " " });
    expect(service.isCompared).toBe(true);

    fireEvent.keyUp(button, { key: " " });
    expect(service.isCompared).toBe(false);
  });

  it("sets each value back on its own, offering it only where the value has left the default", () => {
    const { render, service } = renderPanel();
    const { density, look, yaw } = DEFAULT_VISUAL_ICON_SETTINGS;

    act(() => service.setShown(true));
    expect(render.queryByRole("button", { name: /^Reset to/ })).toBeNull();

    act(() =>
      service.setSettings({
        ...service.settings,
        density: VANILLA_ICON_CELL_SIZE,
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
    expect(render.getByTestId("icon-picture").firstElementChild).toHaveStyle({
      backgroundColor: PICTURE_BACKDROP_COLORS[EPictureBackdrop.LIGHT],
    });
    expect(service.settings).toEqual(DEFAULT_VISUAL_ICON_SETTINGS);

    fireEvent.click(render.getByRole("button", { name: "Grid" }));
    expect(render.getByTestId("icon-picture").firstElementChild).toHaveClass("checkerboard");
  });
});
