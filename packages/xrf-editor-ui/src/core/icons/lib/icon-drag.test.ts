import { describe, expect, it } from "@jest/globals";

import { dragIconLight, dragIconTurn } from "@/core/icons/lib/icon-drag";
import { DEFAULT_ICON_SETTINGS, TIconLight } from "@/core/icons/lib/icon-settings";

describe("dragIconTurn", () => {
  it("turns the model's near side with the pointer, round past half a turn and no further than over its top", () => {
    const from = { ...DEFAULT_ICON_SETTINGS, pitch: 10, yaw: -170 };

    expect(dragIconTurn(from, 0, 0)).toEqual({ pitch: 10, yaw: -170 });
    expect(dragIconTurn(from, 50, 25)).toEqual({ pitch: 20, yaw: 170 });
    expect(dragIconTurn(from, 0, 1000).pitch).toBe(90);
  });
});

describe("dragIconLight", () => {
  const light: TIconLight = { angle: 0, color: [1, 0.5, 0], elevation: 90, intensity: 3 };

  it("moves a light from the viewer's eye towards the edge the pointer goes to", () => {
    expect(dragIconLight(light, 120, 0)).toEqual({ ...light, angle: 0, elevation: 60 });
    expect(dragIconLight(light, 0, -120)).toEqual({ ...light, angle: 90, elevation: 60 });
    expect(dragIconLight(light, -1000, 0)).toMatchObject({ elevation: 0 });
  });

  it("leaves a light not dragged where it stands", () => {
    const key: TIconLight = DEFAULT_ICON_SETTINGS.look.key;

    expect(dragIconLight(key, 0, 0)).toEqual(key);
  });
});
