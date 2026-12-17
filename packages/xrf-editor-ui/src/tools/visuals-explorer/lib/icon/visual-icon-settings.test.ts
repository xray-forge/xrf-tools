import { describe, expect, it } from "@jest/globals";

import {
  DEFAULT_VISUAL_ICON_SETTINGS,
  IVisualIconSettings,
  toVisualIconColor,
  toVisualIconSettings,
} from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

describe("toVisualIconColor", () => {
  it("holds each channel to what the renderer draws", () => {
    expect(toVisualIconColor([4, 0.5, -1])).toEqual([1, 0.5, 0]);
  });
});

describe("toVisualIconSettings", () => {
  it("reads back what was stored", () => {
    const { look } = DEFAULT_VISUAL_ICON_SETTINGS;
    const settings: IVisualIconSettings = {
      ...DEFAULT_VISUAL_ICON_SETTINGS,
      look: { ...look, fill: { ...look.fill, color: [0.1, 0.2, 0.3], intensity: 2 } },
      yaw: -20,
    };

    expect(toVisualIconSettings(JSON.parse(JSON.stringify(settings)))).toEqual(settings);
  });

  it("falls back value by value where what was stored is missing or of another type", () => {
    const { look } = DEFAULT_VISUAL_ICON_SETTINGS;

    expect(toVisualIconSettings(null)).toEqual(DEFAULT_VISUAL_ICON_SETTINGS);
    expect(toVisualIconSettings({ look: { key: { angle: 10, color: "red" }, rim: 4 }, pitch: "up", yaw: 5 })).toEqual({
      ...DEFAULT_VISUAL_ICON_SETTINGS,
      look: { ...look, key: { ...look.key, angle: 10 } },
      yaw: 5,
    });
  });

  it("holds each number to what it is offered within", () => {
    expect(toVisualIconSettings({ columns: 99, look: { contrast: 9 }, rows: 1.6 })).toEqual({
      ...DEFAULT_VISUAL_ICON_SETTINGS,
      columns: 10,
      look: { ...DEFAULT_VISUAL_ICON_SETTINGS.look, contrast: 2 },
      rows: 2,
    });
  });
});
