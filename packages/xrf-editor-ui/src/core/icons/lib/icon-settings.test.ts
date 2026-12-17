import { describe, expect, it } from "@jest/globals";
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";

import { DEFAULT_ICON_SETTINGS, toIconColor, toIconRender, toIconSettings } from "@/core/icons/lib/icon-settings";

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
