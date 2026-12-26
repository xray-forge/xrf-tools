import { describe, expect, it } from "@jest/globals";

import { IShellPanel } from "@/core/shell/panels/shell-panel";

import { TEXTURES_EDITOR_PANELS } from "./textures-editor-panels";

describe("createTexturesEditorPanels", () => {
  it("registers no tree, whatever the session holds", () => {
    expect(TEXTURES_EDITOR_PANELS.map((panel: IShellPanel) => panel.id)).toEqual([
      "descriptor",
      "formats",
      "bump",
      "material",
      "files",
      "channels",
    ]);
    expect(TEXTURES_EDITOR_PANELS.some((panel: IShellPanel) => panel.side === "left")).toBe(false);
  });

  it("opens the descriptor first, because that is what this tool is for", () => {
    // The explorer opens `Material` instead, since it only inspects a texture.
    const open: Array<string> = TEXTURES_EDITOR_PANELS.filter((panel: IShellPanel) => panel.isOpenByDefault).map(
      (panel: IShellPanel) => panel.id
    );

    expect(open).toEqual(["descriptor"]);
  });
});
