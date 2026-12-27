import { beforeEach, describe, expect, it } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";
import { ERenderParallaxMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { LevelParallaxSettings } from "@/core/level/components/viewport/toolbar/world/LevelParallaxSettings";
import { mockLevelViewContainer } from "@/core/level/fixtures/level-container";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";
import { explainRenderSetting } from "@/core/render/lib/settings/schema/render-setting-field";
import { clearLocalStorage } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";

beforeEach(() => {
  clearLocalStorage();
});

describe("LevelParallaxSettings", () => {
  it("sets the view's own mode over the settings, the occlusion strengths settable only then", async () => {
    const { container, renderSettings, view } = mockLevelViewContainer();

    // The settings already draw steep parallax, so the view's choice is what enables parallax occlusion.
    renderSettings.setRendererOverrides({ parallax: { mode: ERenderParallaxMode.STEEP } });

    const { getByRole } = renderWithProviders(<LevelParallaxSettings />, { container });

    expect(getByRole("slider", { name: "Steps" })).toBeDisabled();

    await userEvent.click(getByRole("button", { name: "Parallax occlusion" }));

    expect(view.features.parallax).toEqual({ mode: ERenderParallaxMode.OCCLUSION });
    expect(getByRole("slider", { name: "Steps" })).toBeEnabled();
    expect(getByRole("slider", { name: "Steps" })).toHaveAttribute("aria-valuetext", "8");
    expect(getByRole("slider", { name: "Range" })).toHaveAttribute("aria-valuetext", "60 m");
    expect(getByRole("slider", { name: "Range" })).toHaveAccessibleDescription(
      explainRenderSetting(RENDER_FEATURE_SCHEMA.parallax.range)
    );
  });
});
