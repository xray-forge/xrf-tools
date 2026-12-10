import { afterEach, describe, expect, it } from "@jest/globals";
import { within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ERenderColorSpace } from "@xrf/ipc/types/xrf-renderer-contract";

import {
  ILevelViewContainerDescriptor,
  mockLevelViewContainer,
  renderLevelView,
  TLevelViewRenderResult,
} from "@/core/level/fixtures/level-container";
import { ELevelConsoleProfileSource } from "@/core/level/lib/console-profile/level-console-profile-choice";
import { clearLocalStorage } from "@/core/storage";
import { LevelLightingAction } from "@/tools/level-viewer/components/toolbar/lighting/LevelLightingAction";

function renderAction(descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer()): TLevelViewRenderResult {
  return renderLevelView(<LevelLightingAction />, descriptor);
}

async function openLighting(rendered: TLevelViewRenderResult): Promise<HTMLElement> {
  await userEvent.click(rendered.getByRole("button", { name: "Lighting" }));

  return rendered.findByRole("dialog", { name: "Lighting" });
}

afterEach(() => {
  clearLocalStorage();
});

describe("LevelLightingAction", () => {
  it("lights the view in linear light on asking, over the settings' gamma lighting", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();
    const dialog: HTMLElement = await openLighting(renderAction(descriptor));

    expect(descriptor.renderSettings.rendererFeatures.colorSpace).toBe(ERenderColorSpace.GAMMA);

    await userEvent.click(
      within(within(dialog).getByRole("group", { name: "Space" })).getByRole("button", { name: "Linear" })
    );

    expect(descriptor.view.features.colorSpace).toBe(ERenderColorSpace.LINEAR);
    expect(descriptor.renderSettings.rendererFeatures.colorSpace).toBe(ERenderColorSpace.GAMMA);
  });

  it("keeps the hemisphere's and the authored ambient's scales under linear lighting, the sun tint off", async () => {
    const dialog: HTMLElement = await openLighting(renderAction());
    const light: HTMLElement = within(dialog).getByRole("group", { name: "Light" });
    const scales: HTMLElement = within(dialog).getByRole("group", { name: "Light scales" });

    await userEvent.click(
      within(within(light).getByRole("group", { name: "Space" })).getByRole("button", { name: "Linear" })
    );

    // The hemisphere's scale still scales the sky's irradiance, and the game's flat ambient stays at the authored
    // levels.
    expect(within(scales).getByRole("slider", { name: "Hemisphere" })).toBeEnabled();
    expect(within(scales).getByRole("slider", { name: "Ambient" })).toBeEnabled();
    expect(within(light).getByRole("slider", { name: "Sun tint" })).toBeDisabled();
  });

  it("lights the physical levels by the world's sun, tinted by the weather's, with no flat ambient", async () => {
    const dialog: HTMLElement = await openLighting(renderAction());
    const light: HTMLElement = within(dialog).getByRole("group", { name: "Light" });
    const scales: HTMLElement = within(dialog).getByRole("group", { name: "Light scales" });

    await userEvent.click(
      within(within(light).getByRole("group", { name: "Space" })).getByRole("button", { name: "Linear" })
    );
    await userEvent.click(
      within(within(light).getByRole("group", { name: "Levels" })).getByRole("button", { name: "Physical" })
    );

    expect(within(scales).getByRole("slider", { name: "Ambient" })).toBeDisabled();
    expect(within(light).getByRole("slider", { name: "Sun tint" })).toBeEnabled();
  });

  it("edits the console profile's light scales by hand", async () => {
    const rendered: TLevelViewRenderResult = renderAction();
    const dialog: HTMLElement = await openLighting(rendered);
    const sun: HTMLElement = within(within(dialog).getByRole("group", { name: "Light scales" })).getByRole("slider", {
      name: "Sun",
    });

    sun.focus();
    await userEvent.keyboard("{ArrowRight}");

    expect(rendered.consoleProfileService.choice.source).toBe(ELevelConsoleProfileSource.CUSTOM);
  });
});
