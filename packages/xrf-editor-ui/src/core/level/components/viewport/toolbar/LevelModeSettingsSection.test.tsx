import { beforeEach, describe, expect, it } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";
import { ERenderDebandingMode, ERenderGlassMode, ERenderVolumetricMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { LevelModeSettingsSection } from "@/core/level/components/viewport/toolbar/LevelModeSettingsSection";
import {
  ILevelViewContainerDescriptor,
  mockLevelViewContainer,
  renderLevelView,
} from "@/core/level/fixtures/level-container";
import { DEFAULT_RENDER_DEBANDING_SETTINGS } from "@/core/render/lib/settings/choice/render-feature-defaults";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";
import { explainRenderChoice } from "@/core/render/lib/settings/schema/render-setting-field";
import { clearLocalStorage } from "@/core/storage";

beforeEach(() => {
  clearLocalStorage();
});

describe("LevelModeSettingsSection", () => {
  it("shows the tuned mode's values disabled under the other, and sets them once it is drawn", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    // The settings already draw light shafts, so the view's choice is what enables the froxel volume.
    descriptor.renderSettings.setRendererOverrides({ volumetric: { mode: ERenderVolumetricMode.SHAFTS } });

    const { getByRole, getByText, view } = renderLevelView(
      <LevelModeSettingsSection feature={"volumetric"} />,
      descriptor
    );

    // The explanation is a visible note, not only a tooltip.
    expect(
      getByText(explainRenderChoice(RENDER_FEATURE_SCHEMA.volumetric.mode, ERenderVolumetricMode.SHAFTS)).closest(
        "[data-testid='editor-popover-note']"
      )
    ).not.toBeNull();
    expect(getByRole("slider", { name: "Intensity" })).toBeDisabled();

    await userEvent.click(getByRole("checkbox", { name: "Froxel volume" }));

    expect(view.features.volumetric).toEqual({ mode: ERenderVolumetricMode.FROXELS });
    expect(getByRole("slider", { name: "Intensity" })).toBeEnabled();
    expect(getByRole("slider", { name: "Intensity" })).toHaveAttribute("aria-valuetext", "1.00");
    expect(getByRole("slider", { name: "Anisotropy" })).toHaveAttribute("aria-valuetext", "0.25");
    // The distance comes from the Base preset in the settings.
    expect(getByRole("slider", { name: "Distance" })).toHaveAttribute("aria-valuetext", "80 m");

    await userEvent.click(getByRole("button", { name: "Froxel volume: Back to the settings" }));

    expect(view.features.volumetric).toEqual({});
    expect(getByRole("slider", { name: "Intensity" })).toBeDisabled();
  });

  it("sets one value of the tuned mode for the view, the rest left to the settings", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    descriptor.renderSettings.setRendererOverrides({ volumetric: { mode: ERenderVolumetricMode.SHAFTS } });

    const { getByRole, view } = renderLevelView(<LevelModeSettingsSection feature={"volumetric"} />, descriptor);

    await userEvent.click(getByRole("checkbox", { name: "Froxel volume" }));

    getByRole("slider", { name: "Distance" }).focus();
    await userEvent.keyboard("{ArrowRight}");

    expect(view.features.volumetric).toEqual({ distance: 85, mode: ERenderVolumetricMode.FROXELS });
  });

  it("offers the sky's debanding as its toggle alone", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    descriptor.renderSettings.setRendererOverrides({ debanding: DEFAULT_RENDER_DEBANDING_SETTINGS });

    const { getByRole, queryAllByRole, view } = renderLevelView(
      <LevelModeSettingsSection feature={"debanding"} />,
      descriptor
    );

    await userEvent.click(getByRole("checkbox", { name: "Debanding" }));

    expect(view.features.debanding).toEqual({ mode: ERenderDebandingMode.SMOOTHED });
    expect(queryAllByRole("slider")).toHaveLength(0);
  });

  it("names a feature by its own toggle and values", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    descriptor.renderSettings.setRendererOverrides({ glass: { mode: ERenderGlassMode.BLENDED } });

    const { getByRole, view } = renderLevelView(<LevelModeSettingsSection feature={"glass"} />, descriptor);

    await userEvent.click(getByRole("checkbox", { name: "Refractive glass" }));

    expect(view.features.glass).toEqual({ mode: ERenderGlassMode.REFRACTIVE });
    expect(getByRole("slider", { name: "Refraction" })).toHaveAttribute("aria-valuetext", "1.00");
  });
});
