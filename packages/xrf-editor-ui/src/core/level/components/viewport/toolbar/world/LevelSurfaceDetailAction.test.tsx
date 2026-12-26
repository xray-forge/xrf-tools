import { beforeEach, describe, expect, it } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";
import { ERenderParallaxMode, ERenderTerrainTiling } from "@xrf/ipc/types/xrf-renderer-contract";

import { LevelSurfaceDetailAction } from "@/core/level/components/viewport/toolbar/world/LevelSurfaceDetailAction";
import {
  ILevelViewContainerDescriptor,
  mockLevelViewContainer,
  renderLevelView,
  TLevelViewRenderResult,
} from "@/core/level/fixtures/level-container";
import { DEFAULT_LEVEL_VIEW_OPTIONS } from "@/core/level/lib/view/level-view-options";
import {
  DEFAULT_RENDER_PARALLAX_SETTINGS,
  DEFAULT_RENDER_TERRAIN_SETTINGS,
} from "@/core/render/lib/settings/choice/render-feature-defaults";
import { TRenderParallaxSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { clearLocalStorage } from "@/core/storage";

function renderAction(parallax: TRenderParallaxSettings = DEFAULT_RENDER_PARALLAX_SETTINGS): TLevelViewRenderResult {
  const descriptor: ILevelViewContainerDescriptor = mockLevelViewContainer();

  descriptor.renderSettings.setRendererOverrides({ parallax, terrain: DEFAULT_RENDER_TERRAIN_SETTINGS });

  return renderLevelView(<LevelSurfaceDetailAction />, descriptor);
}

beforeEach(() => {
  clearLocalStorage();
});

describe("LevelSurfaceDetailAction", () => {
  it("opens the surface detail on a click, and turns the normal maps over by their own checkbox", async () => {
    const { getByRole, findByRole, view } = renderAction();

    expect(getByRole("button", { name: "Surface detail" })).toHaveAccessibleDescription("Normal maps");

    await userEvent.click(getByRole("button", { name: "Surface detail" }));
    await findByRole("dialog", { name: "Surface detail" });
    await userEvent.click(getByRole("checkbox", { name: "Normal maps" }));

    expect(view.options).toEqual({
      ...DEFAULT_LEVEL_VIEW_OPTIONS,
      isNormalMapped: !DEFAULT_LEVEL_VIEW_OPTIONS.isNormalMapped,
    });
    // The open popover hides the toolbar behind it from assistive technology.
    expect(getByRole("button", { name: "Surface detail", hidden: true })).toHaveAccessibleDescription("Flat");
  });

  // They have no settings to tune, so they are chosen elsewhere.
  it("offers neither the shadings nor the wireframe and wall marks", async () => {
    const { getByRole, findByRole, queryByRole } = renderAction();

    await userEvent.click(getByRole("button", { name: "Surface detail" }));
    await findByRole("dialog", { name: "Surface detail" });

    expect(queryByRole("option", { name: "Clay" })).toBeNull();
    expect(queryByRole("checkbox", { name: "Wireframe" })).toBeNull();
    expect(queryByRole("checkbox", { name: "Wall marks" })).toBeNull();
  });

  it("turns the parallax off while the settings draw it, and offers it disabled while they draw none", async () => {
    const occluded: TLevelViewRenderResult = renderAction({
      ...DEFAULT_RENDER_PARALLAX_SETTINGS,
      mode: ERenderParallaxMode.OCCLUSION,
    });

    await userEvent.click(occluded.getByRole("button", { name: "Surface detail" }));
    await occluded.findByRole("dialog", { name: "Surface detail" });
    await userEvent.click(occluded.getByRole("checkbox", { name: "Parallax" }));

    expect(occluded.view.options.isParallaxed).toBe(false);
    expect(occluded.getByRole("button", { name: "Surface detail", hidden: true })).toHaveAccessibleDescription(
      "Normal maps, without parallax"
    );

    occluded.unmount();

    const none: TLevelViewRenderResult = renderAction({
      ...DEFAULT_RENDER_PARALLAX_SETTINGS,
      isSteep: false,
      mode: ERenderParallaxMode.STEEP,
    });

    await userEvent.click(none.getByRole("button", { name: "Surface detail" }));
    await none.findByRole("dialog", { name: "Surface detail" });

    expect(none.getByRole("checkbox", { name: "Parallax" })).toBeDisabled();
  });

  it("offers a section's reset only while the view sets its values, and gives them back to the settings", async () => {
    const { getByRole, findByRole, queryByRole, view } = renderAction();

    await userEvent.click(getByRole("button", { name: "Surface detail" }));
    await findByRole("dialog", { name: "Surface detail" });

    expect(queryByRole("button", { name: "Parallax: Back to the settings" })).toBeNull();

    await userEvent.click(getByRole("button", { name: "Parallax occlusion" }));

    expect(view.features.parallax).toEqual({ mode: ERenderParallaxMode.OCCLUSION });

    await userEvent.click(getByRole("button", { name: "Parallax: Back to the settings" }));

    expect(view.features.parallax).toEqual({});
    expect(getByRole("slider", { name: "Steps" })).toBeDisabled();
    expect(queryByRole("button", { name: "Parallax: Back to the settings" })).toBeNull();
  });

  it("varies the terrain's tiling for the view and turns it back to the engine's grid", async () => {
    const { getByRole, findByRole, queryByRole, view } = renderAction();

    await userEvent.click(getByRole("button", { name: "Surface detail" }));
    await findByRole("dialog", { name: "Surface detail" });

    expect(getByRole("checkbox", { name: "Hex tiling" })).not.toBeChecked();

    await userEvent.click(getByRole("checkbox", { name: "Hex tiling" }));

    expect(view.features.terrain).toEqual({ tiling: ERenderTerrainTiling.HEX_TILING });
    expect(getByRole("button", { name: "Hex tiling: Back to the settings" })).toBeInTheDocument();
    expect(getByRole("checkbox", { name: "Hex tiling" })).toBeChecked();

    await userEvent.click(getByRole("checkbox", { name: "Hex tiling" }));

    expect(view.features.terrain).toEqual({ tiling: ERenderTerrainTiling.ENGINE });
    expect(queryByRole("button", { name: "Hex tiling: Back to the settings" })).toBeNull();
  });
});
