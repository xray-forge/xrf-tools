import { afterEach, describe, expect, it } from "@jest/globals";
import { act, within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ERenderBloomMode, ERenderDisplayTransform } from "@xrf/ipc/types/xrf-renderer-contract";

import {
  ILevelViewContainerDescriptor,
  mockLevelViewContainer,
  renderLevelView,
  TLevelViewRenderResult,
} from "@/core/level/fixtures/level-container";
import { ELevelConsoleProfileSource } from "@/core/level/lib/console-profile/level-console-profile-choice";
import { clearLocalStorage } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";
import { LevelPostProcessAction } from "@/tools/level-viewer/components/toolbar/image/LevelPostProcessAction";
import { LevelLightingAction } from "@/tools/level-viewer/components/toolbar/lighting/LevelLightingAction";

function renderAction(): TLevelViewRenderResult {
  const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

  return renderLevelView(<LevelPostProcessAction />, descriptor);
}

async function openPostProcessing(rendered: Pick<TLevelViewRenderResult, "getByRole" | "findByRole">) {
  await userEvent.click(rendered.getByRole("button", { name: "Post-processing" }));

  return rendered.findByRole("dialog", { name: "Post-processing" });
}

async function pickSource(rendered: TLevelViewRenderResult, name: string): Promise<void> {
  await userEvent.click(rendered.getByRole("combobox", { name: "Source" }));
  await userEvent.click(rendered.getByRole("option", { name }));
}

afterEach(() => {
  clearLocalStorage();
});

describe("LevelPostProcessAction", () => {
  it("draws with the settings' console profile, and saves no presets of its own", async () => {
    const rendered: TLevelViewRenderResult = renderAction();
    const { queryByRole, consoleProfileService } = rendered;

    await openPostProcessing(rendered);
    await pickSource(rendered, "Settings");

    expect(consoleProfileService.choice.source).toBe(ELevelConsoleProfileSource.SETTINGS);
    expect(queryByRole("textbox", { name: "Preset name" })).not.toBeInTheDocument();
  });

  it("offers XRF's, Anomaly's and OpenXRay's own profiles whatever game is open, light scales included", async () => {
    const rendered: TLevelViewRenderResult = renderAction();
    const { consoleProfileService } = rendered;

    await openPostProcessing(rendered);
    await pickSource(rendered, "XRF");

    expect(consoleProfileService.choice.source).toBe(ELevelConsoleProfileSource.XRF);
    expect(consoleProfileService.consoleProfile.lightScales).toEqual({ ambient: 0.1, hemi: 0.6, sun: 1 });
    expect(consoleProfileService.consoleProfile.exposure.middleGray).toBe(1.1);

    await pickSource(rendered, "Anomaly");

    expect(consoleProfileService.choice.source).toBe(ELevelConsoleProfileSource.ANOMALY);
    expect(consoleProfileService.consoleProfile.lightScales.sun).toBe(2);
    expect(consoleProfileService.consoleProfile.exposure.middleGray).toBe(1.5);

    await pickSource(rendered, "OpenXRay");

    expect(consoleProfileService.consoleProfile.lightScales.sun).toBe(1);
    expect(consoleProfileService.consoleProfile.exposure.middleGray).toBe(1);
  });

  it("keeps the values edited by hand to go back to after another profile is picked", async () => {
    const rendered: TLevelViewRenderResult = renderAction();
    const { consoleProfileService } = rendered;

    act(() =>
      consoleProfileService.edit({
        ...consoleProfileService.consoleProfile,
        lightScales: { ...consoleProfileService.consoleProfile.lightScales, sun: 3 },
      })
    );

    await openPostProcessing(rendered);
    await pickSource(rendered, "Settings");
    await pickSource(rendered, "Edited by hand");

    expect(consoleProfileService.choice.source).toBe(ELevelConsoleProfileSource.CUSTOM);
    expect(consoleProfileService.consoleProfile.lightScales.sun).toBe(3);
  });

  it("draws the mip-chain bloom on asking, its strengths in place of the engine bloom's", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

    // The settings use the engine bloom, so the view's choice is what enables the mip chain.
    descriptor.renderSettings.setRendererOverrides({ mipChainBloom: { mode: ERenderBloomMode.SEPARABLE } });

    const rendered = renderWithProviders(<LevelPostProcessAction />, { container: descriptor.container });
    const { getAllByRole, getByRole } = rendered;

    await openPostProcessing(rendered);

    expect(getByRole("checkbox", { name: "Engine bloom" })).toBeEnabled();
    expect(getByRole("slider", { name: "Vibrance" })).toBeDisabled();

    await userEvent.click(getByRole("button", { name: "Mip chain" }));

    expect(descriptor.view.features.mipChainBloom).toEqual({ mode: ERenderBloomMode.MIP_CHAIN });
    expect(getByRole("checkbox", { name: "Engine bloom" })).toBeDisabled();
    expect(getByRole("slider", { name: "Radius" })).toBeDisabled();

    // Each bloom has a threshold of its own, the mip chain's below.
    const [engineThreshold, mipChainThreshold]: Array<HTMLElement> = getAllByRole("slider", { name: "Threshold" });

    expect(engineThreshold).toBeDisabled();
    expect(mipChainThreshold).toHaveAttribute("aria-valuetext", "5.0");
    expect(getByRole("slider", { name: "Vibrance" })).toHaveAttribute("aria-valuetext", "1.0");
  });

  it("offers linear lighting's display transform, but off under gamma lighting", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();
    const rendered = renderWithProviders(<LevelPostProcessAction />, { container: descriptor.container });
    const dialog: HTMLElement = await openPostProcessing(rendered);

    for (const section of ["Exposure", "Display", "Bloom", "Image", "Debanding"]) {
      expect(within(dialog).getByRole("group", { name: section })).toBeInTheDocument();
    }

    expect(within(dialog).queryByRole("group", { name: "Light" })).not.toBeInTheDocument();

    const display: HTMLElement = within(dialog).getByRole("group", { name: "Display" });
    const exposure: HTMLElement = within(dialog).getByRole("group", { name: "Exposure" });

    expect(within(display).getByRole("button", { name: "AgX" })).toBeDisabled();
    expect(within(exposure).getByRole("slider", { name: "Compensation" })).toBeDisabled();
    expect(within(exposure).getByRole("slider", { name: "Middle gray" })).toBeEnabled();
  });

  it("shows linear lighting, turned on under Lighting, through the view's own display transform", async () => {
    const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();
    const rendered = renderWithProviders(
      <>
        <LevelLightingAction />
        <LevelPostProcessAction />
      </>,
      { container: descriptor.container }
    );
    const { getByRole, findByRole } = rendered;

    await userEvent.click(getByRole("button", { name: "Lighting" }));

    const lighting: HTMLElement = await findByRole("dialog", { name: "Lighting" });

    await userEvent.click(
      within(within(lighting).getByRole("group", { name: "Space" })).getByRole("button", { name: "Linear" })
    );
    await userEvent.keyboard("{Escape}");

    const dialog: HTMLElement = await openPostProcessing(rendered);
    const exposure: HTMLElement = within(dialog).getByRole("group", { name: "Exposure" });

    await userEvent.click(within(dialog).getByRole("button", { name: "AgX" }));

    expect(descriptor.view.features.displayTransform).toBe(ERenderDisplayTransform.AGX);
    expect(descriptor.renderSettings.rendererFeatures.displayTransform).toBe(ERenderDisplayTransform.EXTENDED_REINHARD);
    expect(within(exposure).getByRole("slider", { name: "Compensation" })).toBeEnabled();
    // Linear lighting meters by histogram and ignores the engine meter's values.
    expect(within(exposure).getByRole("slider", { name: "Middle gray" })).toBeDisabled();
  });
});
