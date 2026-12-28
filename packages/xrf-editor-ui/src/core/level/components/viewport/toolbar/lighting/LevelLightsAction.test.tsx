import { beforeEach, describe, expect, it } from "@jest/globals";
import { within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ERenderLightFalloff, ERenderLightShafts, ERenderVolumetricMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { LevelLightsAction } from "@/core/level/components/viewport/toolbar/lighting/LevelLightsAction";
import {
  ILevelViewContainerDescriptor,
  mockLevelViewContainer,
  renderLevelView,
} from "@/core/level/fixtures/level-container";
import { ILevelFeatureOptions } from "@/core/level/lib/features/level-feature-options";
import { clearLocalStorage } from "@/core/storage";

beforeEach(() => {
  clearLocalStorage();
});

describe("LevelLightsAction", () => {
  it("goes back to the settings for the lights, leaving the other groups alone", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();
    const before: ILevelFeatureOptions = { ...descriptor.view.features, lights: { isShadowed: false } };

    descriptor.view.setFeatures(before);

    const { getByRole, findByRole, queryByRole, view } = renderLevelView(<LevelLightsAction />, descriptor);

    await userEvent.pointer({ keys: "[MouseRight]", target: getByRole("button", { name: "Lights" }) });
    await findByRole("dialog", { name: "Lights" });

    const shadows: HTMLElement = getByRole("group", { name: "Shadows" });

    expect(within(shadows).getByRole("checkbox", { name: "Shadows" })).not.toBeChecked();
    expect(
      within(within(shadows).getByRole("group", { name: "Filter" })).getByRole("button", { name: "Soft" })
    ).toBeDisabled();

    await userEvent.click(getByRole("button", { name: "Lights: Back to the settings" }));

    expect(view.features).toEqual({ ...before, lights: {} });
    expect(queryByRole("button", { name: "Lights: Back to the settings" })).toBeNull();
  });

  it("opens on a click, saying why, while the settings keep the lights off", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    descriptor.renderSettings.setRendererOverrides({ lights: { isEnabled: false } });

    const { getByRole, findByRole } = renderLevelView(<LevelLightsAction />, descriptor);

    expect(getByRole("button", { name: "Lights" })).toHaveAccessibleDescription(
      "Lights are off in Settings, under Rendering"
    );

    await userEvent.click(getByRole("button", { name: "Lights" }));

    expect(await findByRole("dialog", { name: "Lights" })).toHaveTextContent(
      "Lights are off in Settings, under Rendering"
    );
  });

  it("lets the lights fall off by the game's curve on asking, physically by default", async () => {
    const { getByRole, findByRole, view } = renderLevelView(<LevelLightsAction />, mockLevelViewContainer());

    await userEvent.pointer({ keys: "[MouseRight]", target: getByRole("button", { name: "Lights" }) });
    await findByRole("dialog", { name: "Lights" });

    const falloff: HTMLElement = getByRole("group", { name: "Falloff" });

    expect(within(falloff).getByRole("button", { name: "Physical" })).toHaveAttribute("aria-pressed", "true");

    await userEvent.click(within(falloff).getByRole("button", { name: "Engine" }));

    expect(view.features.lights).toEqual({ falloff: ERenderLightFalloff.ENGINE });
  });

  it("gives every shadowed light shafts on asking, the engine's own by default", async () => {
    const { getByRole, findByRole, view } = renderLevelView(<LevelLightsAction />, mockLevelViewContainer());

    await userEvent.pointer({ keys: "[MouseRight]", target: getByRole("button", { name: "Lights" }) });
    await findByRole("dialog", { name: "Lights" });

    const shafts: HTMLElement = within(getByRole("group", { name: "Shafts" })).getByRole("group", { name: "From" });

    expect(within(shafts).getByRole("button", { name: "Engine" })).toHaveAttribute("aria-pressed", "true");

    await userEvent.click(within(shafts).getByRole("button", { name: "Every light" }));

    expect(view.features.lights).toEqual({ shafts: ERenderLightShafts.SHADOWED });
  });

  it("sets the view's volumetric light beside the lights' shafts it draws", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    descriptor.renderSettings.setRendererOverrides({ volumetric: { mode: ERenderVolumetricMode.OFF } });

    const { getByRole, findByRole, view } = renderLevelView(<LevelLightsAction />, descriptor);

    await userEvent.pointer({ keys: "[MouseRight]", target: getByRole("button", { name: "Lights" }) });
    await findByRole("dialog", { name: "Lights" });

    expect(getByRole("checkbox", { name: "Shafts" })).toBeDisabled();

    await userEvent.click(getByRole("checkbox", { name: "Froxel volume" }));

    expect(view.features.volumetric).toEqual({ mode: ERenderVolumetricMode.FROXELS });
    expect(getByRole("checkbox", { name: "Shafts" })).toBeEnabled();
  });
});
