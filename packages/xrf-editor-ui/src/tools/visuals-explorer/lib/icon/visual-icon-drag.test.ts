import { describe, expect, it } from "@jest/globals";

import { dragVisualIconLight, dragVisualIconTurn } from "@/tools/visuals-explorer/lib/icon/visual-icon-drag";
import { DEFAULT_VISUAL_ICON_SETTINGS, TVisualIconLight } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

describe("dragVisualIconTurn", () => {
  it("turns the model's near side with the pointer, round past half a turn and no further than over its top", () => {
    const from = { ...DEFAULT_VISUAL_ICON_SETTINGS, pitch: 10, yaw: -170 };

    expect(dragVisualIconTurn(from, 0, 0)).toEqual({ pitch: 10, yaw: -170 });
    expect(dragVisualIconTurn(from, 50, 25)).toEqual({ pitch: 20, yaw: 170 });
    expect(dragVisualIconTurn(from, 0, 1000).pitch).toBe(90);
  });
});

describe("dragVisualIconLight", () => {
  const light: TVisualIconLight = { angle: 0, color: [1, 0.5, 0], elevation: 90, intensity: 3 };

  it("moves a light from the viewer's eye towards the edge the pointer goes to", () => {
    expect(dragVisualIconLight(light, 120, 0)).toEqual({ ...light, angle: 0, elevation: 60 });
    expect(dragVisualIconLight(light, 0, -120)).toEqual({ ...light, angle: 90, elevation: 60 });
    expect(dragVisualIconLight(light, -1000, 0)).toMatchObject({ elevation: 0 });
  });

  it("leaves a light not dragged where it stands", () => {
    const key: TVisualIconLight = DEFAULT_VISUAL_ICON_SETTINGS.look.key;

    expect(dragVisualIconLight(key, 0, 0)).toEqual(key);
  });
});
