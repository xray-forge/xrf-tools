import { describe, expect, it } from "@jest/globals";
import { RenderResult } from "@testing-library/react";

import { renderWithTheme } from "#/testing/render";

import { EditorToolbarLocation } from "./EditorToolbarLocation";

describe("EditorToolbarLocation", () => {
  it("shows the one path that opens a loose file", () => {
    const render: RenderResult = renderWithTheme(
      <EditorToolbarLocation location={{ path: "C:\\gamedata\\textures\\ston\\ston_beton05.dds" }} />
    );

    expect(render.getByTestId("editor-toolbar-location")).toHaveTextContent(
      "C:\\gamedata\\textures\\ston\\ston_beton05.dds"
    );
  });

  it("names the archive a packed session was opened on, and nothing inside it", () => {
    // The editor's own header names the open file, so the crumb stays the same as files are chosen in the tree.
    const render: RenderResult = renderWithTheme(
      <EditorToolbarLocation location={{ path: "D:\\game\\db\\gamedata.db0" }} />
    );

    expect(render.getByTestId("editor-toolbar-location")).toHaveTextContent("D:\\game\\db\\gamedata.db0");
  });
});
