import { describe, expect, it } from "@jest/globals";
import { ERenderAntialiasing } from "@xrf/ipc/types/xrf-renderer-contract";

import {
  RENDER_FEATURE_CHOICE_GROUPS,
  resolveRenderFeatures,
} from "@/core/render/lib/settings/choice/render-feature-choice";
import { IRenderFeatureSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { ERenderPreset } from "@/core/render/lib/settings/choice/render-preset";

import {
  ERenderSettingsTab,
  IRenderSettingsTab,
  isCustomRenderSettingsTab,
  isPresetRenderSettingsTab,
  RENDER_SETTINGS_TABS,
} from "./render-settings-tabs";

function getTab(id: ERenderSettingsTab): IRenderSettingsTab {
  return RENDER_SETTINGS_TABS.find((tab: IRenderSettingsTab) => tab.id === id) as IRenderSettingsTab;
}

describe("render settings tabs", () => {
  // A feature added later has to be given a tab, or no tab would draw it nor mark it changed; the tunables the level's
  // look and the weather set are no choice's, so no tab draws them.
  it("gives every feature group a choice sets exactly one tab", () => {
    const owned: Array<keyof IRenderFeatureSettings> = RENDER_SETTINGS_TABS.flatMap(
      (tab: IRenderSettingsTab) => tab.features
    );

    expect([...owned].sort()).toEqual([...RENDER_FEATURE_CHOICE_GROUPS].sort());
  });

  it("shows the preset over every tab but Display, which nothing of a preset's sets", () => {
    expect(
      RENDER_SETTINGS_TABS.filter((tab: IRenderSettingsTab) => !isPresetRenderSettingsTab(tab)).map(
        (tab: IRenderSettingsTab) => tab.id
      )
    ).toEqual([ERenderSettingsTab.DISPLAY]);
  });

  it("marks a tab changed where what it sets differs from the preset, and not for a value the preset has", () => {
    const choice = {
      overrides: { antialiasing: ERenderAntialiasing.TAA, grass: { isEnabled: false } },
      preset: ERenderPreset.BASE,
    };

    const features = resolveRenderFeatures(choice);

    expect(isCustomRenderSettingsTab(getTab(ERenderSettingsTab.WORLD), features, choice.preset)).toBe(true);
    expect(isCustomRenderSettingsTab(getTab(ERenderSettingsTab.IMAGE), features, choice.preset)).toBe(false);
    expect(isCustomRenderSettingsTab(getTab(ERenderSettingsTab.DISPLAY), features, choice.preset)).toBe(false);
  });
});
