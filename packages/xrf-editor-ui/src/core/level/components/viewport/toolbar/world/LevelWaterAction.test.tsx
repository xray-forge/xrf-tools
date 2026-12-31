import { beforeEach, describe, expect, it } from "@jest/globals";
import { within } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ERenderWaterMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { LevelWaterAction } from "@/core/level/components/viewport/toolbar/world/LevelWaterAction";
import {
  ILevelViewContainerDescriptor,
  mockLevelViewContainer,
  renderLevelView,
  TLevelViewRenderResult,
} from "@/core/level/fixtures/level-container";
import {
  DEFAULT_RENDER_REFLECTION_SETTINGS,
  DEFAULT_RENDER_WATER_SETTINGS,
} from "@/core/render/lib/settings/choice/render-feature-defaults";
import { clearLocalStorage } from "@/core/storage";

async function renderOpenAction(
  setup: (descriptor: ILevelViewContainerDescriptor) => void = () => {}
): Promise<TLevelViewRenderResult> {
  const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

  descriptor.renderSettings.setRendererOverrides({ water: DEFAULT_RENDER_WATER_SETTINGS });
  setup(descriptor);

  const rendered: TLevelViewRenderResult = renderLevelView(<LevelWaterAction />, descriptor);

  await userEvent.pointer({ keys: "[MouseRight]", target: rendered.getByRole("button", { name: "Water" }) });
  await rendered.findByRole("dialog", { name: "Water" });

  return rendered;
}

beforeEach(() => {
  clearLocalStorage();
});

describe("LevelWaterAction", () => {
  it("draws the water refractive on asking, its values settable only then, and back to the settings", async () => {
    const { getByRole, queryByRole, view } = await renderOpenAction();
    const under: HTMLElement = getByRole("group", { name: "Under the surface" });

    expect(within(under).getByRole("slider", { name: "Refraction" })).toBeDisabled();
    expect(within(getByRole("group", { name: "Waves" })).getByRole("slider", { name: "Height" })).toBeEnabled();
    expect(queryByRole("button", { name: "Water: Back to the settings" })).toBeNull();

    await userEvent.click(getByRole("button", { name: "Refractive" }));

    expect(view.features.water).toEqual({ mode: ERenderWaterMode.REFRACTIVE });
    expect(within(under).getByRole("slider", { name: "Refraction" })).toBeEnabled();

    await userEvent.click(getByRole("button", { name: "Water: Back to the settings" }));

    expect(view.features.water).toEqual({});
  });

  it("leaves the waves and the reflection of flat colour water unset, and the strength that particles distort by", async () => {
    const { getByRole, view } = await renderOpenAction();

    await userEvent.click(getByRole("button", { name: "Flat colour" }));

    expect(view.features.water).toEqual({ mode: ERenderWaterMode.FLAT_COLOR });
    expect(within(getByRole("group", { name: "Waves" })).getByRole("slider", { name: "Height" })).toBeDisabled();
    expect(within(getByRole("group", { name: "Reflection" })).getByRole("slider", { name: "Sky" })).toBeDisabled();
    expect(within(getByRole("group", { name: "Distortion" })).getByRole("slider", { name: "Strength" })).toBeEnabled();
  });

  it("sets the distortion's strength only while the water distorts", async () => {
    const { getByRole, view } = await renderOpenAction(({ view }) =>
      view.setFeatures({ ...view.features, water: { isDistorted: false } })
    );
    const distortion: HTMLElement = getByRole("group", { name: "Distortion" });

    expect(within(distortion).getByRole("slider", { name: "Strength" })).toBeDisabled();

    await userEvent.click(within(distortion).getByRole("checkbox", { name: "Distortion" }));

    expect(view.features.water).toEqual({ isDistorted: true });
    expect(within(distortion).getByRole("slider", { name: "Strength" })).toBeEnabled();
  });

  it("offers the weather's reflection strength in a section of its own, with no reset while it is the weather's", async () => {
    const { getByRole, queryByRole } = await renderOpenAction();
    const weather: HTMLElement = getByRole("group", { name: "Weather" });

    expect(within(weather).getByRole("slider", { name: "Intensity" })).toBeInTheDocument();
    expect(queryByRole("button", { name: "Weather: Reset to the weather" })).toBeNull();
  });

  it("says what the refractive water reflects, by the reflections' settings", async () => {
    const { getByText } = await renderOpenAction(({ renderSettings }) =>
      renderSettings.setRendererOverrides({
        reflections: { ...DEFAULT_RENDER_REFLECTION_SETTINGS, isWaterReflected: false },
        water: { ...DEFAULT_RENDER_WATER_SETTINGS, mode: ERenderWaterMode.REFRACTIVE },
      })
    );

    expect(getByText("It reflects the sky's cube alone: Reflections, Water reflects the screen.")).toBeInTheDocument();
  });
});
