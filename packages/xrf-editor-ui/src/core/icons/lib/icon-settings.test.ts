import { describe, expect, it } from "@jest/globals";
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";

import {
  DEFAULT_ICON_SETTINGS,
  describeIconChange,
  toIconColor,
  toIconRender,
  toIconSettings,
} from "@/core/icons/lib/icon-settings";

describe("toIconColor", () => {
  it("holds each channel to what the renderer draws", () => {
    expect(toIconColor([4, 0.5, -1])).toEqual([1, 0.5, 0]);
  });
});

describe("toIconRender", () => {
  it("gives back how an icon is drawn, with the model it is drawn from", () => {
    const render: IconRenderConfig = toIconRender(
      { ...DEFAULT_ICON_SETTINGS, yaw: 30 },
      { hiddenBones: ["wpn_scope"], visual: "meshes\\ak74.ogf" }
    );

    expect(render).toMatchObject({ hiddenBones: ["wpn_scope"], view: { yaw: 30 }, visual: "meshes\\ak74.ogf" });
    expect(toIconSettings(render)).toEqual({ ...DEFAULT_ICON_SETTINGS, yaw: 30 });
  });
});

describe("describeIconChange", () => {
  it("names the one setting a change changes, the look for several of it, and the icon for more", () => {
    const { look } = DEFAULT_ICON_SETTINGS;

    expect(describeIconChange(DEFAULT_ICON_SETTINGS, { ...DEFAULT_ICON_SETTINGS, yaw: 12 })).toBe("yaw");
    expect(
      describeIconChange(DEFAULT_ICON_SETTINGS, {
        ...DEFAULT_ICON_SETTINGS,
        look: { ...look, key: { ...look.key, angle: 3 } },
      })
    ).toBe("key light");
    expect(
      describeIconChange(DEFAULT_ICON_SETTINGS, {
        ...DEFAULT_ICON_SETTINGS,
        look: { ...look, bounce: 0.37, contrast: 1.73 },
      })
    ).toBe("look");
    expect(
      describeIconChange(DEFAULT_ICON_SETTINGS, { ...DEFAULT_ICON_SETTINGS, look: { ...look, bounce: 0.37 }, roll: 4 })
    ).toBe("icon");
  });
});
